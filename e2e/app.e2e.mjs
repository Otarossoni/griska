// The real app, its Rust and its audio, driven as a user would. Run by e2e/run.sh.
import { spawn, execFileSync } from "node:child_process";
import { after, before, describe, test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, mkdirSync, readFileSync, readdirSync, renameSync, writeFileSync } from "node:fs";
import { Key, openApp, sleep, waitFor } from "./webdriver.mjs";

const RUN = process.env.E2E_RUN;
const SPEECH = `${RUN}/speech.wav`;
const TONE = `${RUN}/tone.wav`;

let app;

/** Plays a file into the virtual microphone or the speakers, in the background. */
function play(file, sink) {
  const child = spawn("paplay", ["-d", sink, file], { stdio: "ignore" });
  return new Promise((resolve) => child.on("exit", resolve));
}

const text = () => app.run(() => document.body.innerText);

/** Clicks the button with this text or label. In the page, as a click would. */
async function click(label, { within } = {}) {
  await waitFor(
    app,
    (wanted, scope) => {
      const root = scope ? document.querySelector(scope) : document;
      const button = [...(root?.querySelectorAll("button, [role=menuitemradio]") ?? [])].find(
        (element) =>
          !element.disabled &&
          (element.textContent.trim() === wanted || element.getAttribute("aria-label") === wanted),
      );
      button?.click();
      return Boolean(button);
    },
    { label: `button ${label}`, args: [label, within ?? null] },
  );
  await sleep(300);
}

/** Clicks through the web view, with the pointer, so that the field with the focus loses it first. */
async function pointerClick(label) {
  await waitFor(
    app,
    (wanted) => {
      const button = [...document.querySelectorAll("button")].find(
        (element) => element.textContent.trim() === wanted || element.getAttribute("aria-label") === wanted,
      );
      button?.setAttribute("data-e2e-target", "");
      return Boolean(button);
    },
    { label: `button ${label}`, args: [label] },
  );
  await app.click(await app.find("[data-e2e-target]"));
  await app.run(() => document.querySelector("[data-e2e-target]")?.removeAttribute("data-e2e-target"));
  await sleep(300);
}

async function waitText(wanted, timeout = 10_000) {
  try {
    return await waitFor(app, (value) => document.body.innerText.includes(value), { label: wanted, args: [wanted], timeout });
  } catch (error) {
    const notices = await app.run(() => [...document.querySelectorAll("li[role=status]")].map((n) => n.textContent));
    const titles = (await recordings()).map(({ title }) => title);
    throw new Error(`${error.message}; notices ${JSON.stringify(notices)}; recordings ${JSON.stringify(titles)}`);
  }
}

const recordings = () => app.invoke("list_recordings");

/** Gives the focus to an element and presses keys, through the web view, as the keyboard does. */
async function press(css, ...keys) {
  if (css) await app.run((selector) => document.querySelector(selector)?.focus(), css);
  await app.keys(...keys);
  await sleep(400);
}

async function goTo(screen) {
  await app.run((name) => {
    const item = [...document.querySelectorAll("aside button, nav button")].find((element) =>
      element.textContent.trim().startsWith(name),
    );
    item?.click();
  }, screen);
  await sleep(400);
}

/** Records for a while, with speech in the microphone and a tone in the speakers. */
async function record(seconds) {
  await goTo("Home");
  await click("Start recording");
  await waitText("Recording");
  await Promise.all([play(SPEECH, "mic_feed"), play(TONE, "speakers"), sleep(seconds * 1000)]);
}

/** The peak of a part of a track saved in FLAC, from 0 to 1. */
function peak(id, track, from, seconds) {
  const file = `${process.env.XDG_DATA_HOME}/com.otarossoni.griska/recordings/${id}/${track}.flac`;
  const pcm = execFileSync(
    "ffmpeg",
    ["-loglevel", "error", "-ss", `${from}`, "-t", `${seconds}`, "-i", file, "-f", "s16le", "-"],
    { maxBuffer: 1 << 28 },
  );
  const samples = new Int16Array(pcm.buffer.slice(pcm.byteOffset, pcm.byteOffset + pcm.length));
  return samples.reduce((loudest, sample) => Math.max(loudest, Math.abs(sample)), 0) / 32768;
}

/** The last recording, after its conversion. */
async function converted() {
  const ready = async () => (await recordings())[0]?.state === "ready";
  for (let i = 0; i < 60 && !(await ready()); i += 1) await sleep(500);
  return (await recordings())[0];
}

before(async () => {
  execFileSync("espeak-ng", [
    "-s", "140", "-w", SPEECH,
    "Good morning team. This is the weekly planning meeting. We will review the budget today.",
  ]);
  execFileSync("ffmpeg", ["-loglevel", "error", "-f", "lavfi", "-i", "sine=frequency=440:duration=6", TONE]);
  app = await openApp(process.env.APP);
  await waitText("Virtual_Microphone", 30_000);
});
after(async () => app?.close());

describe("a recording", () => {
  test("shows the format and the size, keeps a name typed just before stopping, and opens", async () => {
    await record(3);
    const size = await waitFor(app, () => document.body.innerText.match(/FLAC · ([\d.,]+ [KM]B)/)?.[1]);
    await sleep(1200);
    const later = await app.run(() => document.body.innerText.match(/FLAC · ([\d.,]+ [KM]B)/)?.[1]);
    assert.notEqual(later, size, "the size grows");

    // Types a new name and clicks Stop without pressing Enter.
    await app.run(() => document.querySelector('button[title="Rename"]')?.click());
    const field = await app.find('input[aria-label="Recording name"]');
    await app.type(field, "Budget review");
    await pointerClick("Stop recording");

    await waitText("“Budget review” was saved.");
    await waitFor(app, () => [...document.querySelectorAll("h2")].some((h) => h.textContent.includes("Budget review")));
    const [saved] = await waitFor(app, () => true).then(recordings);
    assert.equal(saved.title, "Budget review");
    assert.equal(saved.tracks.length, 2);
    assert.ok(saved.durationSeconds >= 3, `duration ${saved.durationSeconds}`);
  });

  test("converts to FLAC and transcribes what was said", async () => {
    await waitFor(app, () => true);
    const ready = async () => (await recordings())[0]?.state === "ready";
    for (let i = 0; i < 60 && !(await ready()); i += 1) await sleep(500);
    assert.ok(await ready(), "converted");

    await click("Transcribe");
    await waitFor(app, () => /budget|planning|meeting/i.test(document.querySelector("main")?.innerText ?? ""), {
      timeout: 120_000,
      label: "transcript",
    });
  });

  test("plays", async () => {
    await click("Audio");
    await click("Play");
    await waitFor(app, () => [...document.querySelectorAll("button")].some((b) => b.getAttribute("aria-label") === "Pause"));
    await click("Pause");
  });

  test("renames with F2 and deletes with Del, on the screen of the recording", async () => {
    await press("body", Key.F2);
    const field = await app.find('input[aria-label="Recording name"]');
    await app.type(field, "Budget 2027" + Key.Enter);
    await waitFor(app, () => [...document.querySelectorAll("h2")].some((h) => h.textContent === "Budget 2027"));
    assert.equal((await recordings())[0].title, "Budget 2027");

    await press("body", Key.Delete);
    await click("Delete", { within: '[role="alertdialog"]' });
    await waitFor(app, async () => true);
    assert.deepEqual(await recordings(), []);
  });
});

describe("the less common paths of a recording", () => {
  test("a pause stops the size", async () => {
    await record(1);
    await click("Pause");
    await waitText("Paused");
    const size = await app.run(() => document.body.innerText.match(/FLAC · ([\d.,]+ [KM]B)/)?.[1]);
    await sleep(1500);
    assert.equal(await app.run(() => document.body.innerText.match(/FLAC · ([\d.,]+ [KM]B)/)?.[1]), size);
    await click("Resume");
    await click("Discard recording");
    await click("Discard", { within: '[role="alertdialog"]' });
    await waitText("Start recording");
    assert.deepEqual(await recordings(), [], "nothing is left of a discarded recording");
  });

  test("a source turned off goes on in silence, and the other one is recorded", async () => {
    await goTo("Home");
    await click("Start recording");
    await waitText("Recording");
    await click("Turn off Microphone");
    await waitFor(app, () => document.querySelector('button[aria-label="Turn on Microphone"]'));
    await Promise.all([play(SPEECH, "mic_feed"), play(TONE, "speakers")]);

    // The same state on the other screens, where it is turned on again.
    await goTo("Recordings");
    await click("Turn on Microphone");
    await click("Turn off System audio");
    await waitFor(app, () => document.querySelector('button[aria-label="Turn on System audio"]'));
    await Promise.all([play(SPEECH, "mic_feed"), play(TONE, "speakers")]);
    await click("Stop");
    await waitText("was saved.");

    const { id, durationSeconds, warnings } = await converted();
    assert.deepEqual(warnings, []);
    // Far from the middle, where the two sources were changed.
    const end = durationSeconds - 4;
    assert.equal(peak(id, "microphone", 2, 3), 0, "the microphone was off");
    assert.ok(peak(id, "system", 2, 3) > 0.01, "the system audio was on");
    assert.ok(peak(id, "microphone", end, 3) > 0.01, "the microphone is on again");
    assert.equal(peak(id, "system", end, 3), 0, "the system audio is off");

    await app.invoke("delete_recordings", { ids: [id] });
  });

  test("a microphone unplugged in the middle is recorded again when it returns", async () => {
    const modules = execFileSync("pactl", ["list", "short", "modules"]).toString();
    const remap = modules.split("\n").find((line) => line.includes("source_name=virtual_mic"))?.split("\t")[0];
    await record(1);
    execFileSync("pactl", ["unload-module", remap]);
    await waitText("Disconnected", 15_000);
    await sleep(3000);
    execFileSync("pactl", [
      "load-module", "module-remap-source", "master=mic_feed.monitor", "source_name=virtual_mic",
      "source_properties=device.description=Virtual_Microphone",
    ]);
    execFileSync("pactl", ["set-default-source", "virtual_mic"]);
    await waitText("The microphone is back", 15_000);
    await waitFor(app, () => !document.body.innerText.includes("Disconnected"));
    await play(SPEECH, "mic_feed");
    await click("Stop recording");
    await waitText("was saved.");

    const { id, durationSeconds, warnings } = await converted();
    assert.deepEqual(warnings, [
      "The microphone was disconnected. Its track is silent until it returns.",
    ]);
    assert.ok(peak(id, "microphone", 0, 3) > 0.01, "recorded before");
    assert.ok(peak(id, "microphone", durationSeconds - 4, 3) > 0.01, "recorded after");
  });
});

describe("the library", () => {
  test("renames with F2 and deletes with Del", async () => {
    await goTo("Recordings");
    await waitFor(app, () => document.querySelector("[data-recording-id] button"));
    await press("[data-recording-id] button", Key.F2);
    const field = await app.find('[role="dialog"] input');
    await app.type(field, "Unplugged" + Key.Enter);
    await waitText("Unplugged");
    assert.equal((await recordings())[0].title, "Unplugged");

    await press("[data-recording-id] button", Key.Delete);
    await click("Delete", { within: '[role="alertdialog"]' });
    await sleep(500);
    assert.deepEqual(await recordings(), []);
  });
});

describe("a dictation", () => {
  test("writes what was said, and keeps it in the history", async () => {
    await goTo("Dictation");
    await click("Start dictation");
    await waitText("Listening");
    await play(SPEECH, "mic_feed");
    await sleep(1500);
    await click("Finish");
    const dictated = await waitFor(
      app,
      () => document.querySelector('textarea[aria-label="Dictated text"]')?.value.trim(),
      { timeout: 60_000, label: "dictated text" },
    );
    assert.match(dictated, /budget|planning|meeting/i);
    const history = await app.invoke("list_dictated_texts");
    const shown = await app.run(() => document.querySelector('textarea[aria-label="Dictated text"]')?.value);
    assert.equal(history[0]?.text, shown, `saved ${JSON.stringify(history.map(({ text }) => text))}, shown ${JSON.stringify(shown)}`);
  });
});

describe("the settings", () => {
  test("record in WAV after choosing it, and keep the choice after a restart", async () => {
    await goTo("Settings");
    await click("Recording", { within: 'nav[aria-label="Categories"]' });
    await click("WAV");
    await record(1);
    assert.match(await text(), /WAV · /);
    await click("Stop recording");
    await waitText("was saved.");
    assert.equal((await recordings())[0].format, "wav");

    await app.close();
    app = await openApp(process.env.APP);
    await waitText("Virtual_Microphone", 30_000);
    assert.equal((await app.invoke("get_settings")).audioFormat, "wav");
    assert.equal((await recordings()).length, 1);
  });
});

describe("Obsidian", () => {
  const vault = `${RUN}/vault`;
  const notes = () => (existsSync(`${vault}/Griska`) ? readdirSync(`${vault}/Griska`).sort() : []);

  async function transcribed(title) {
    await record(3);
    await click("Stop recording");
    await waitText("was saved.");
    const { id } = await converted();
    await app.invoke("rename_recording", { id, title });
    await click("Transcribe");
    await waitFor(app, () => /budget|planning|meeting/i.test(document.querySelector("main")?.innerText ?? ""), {
      timeout: 120_000,
      label: "transcript",
    });
    return id;
  }

  async function until(condition, label) {
    for (let i = 0; i < 40 && !(await condition()); i += 1) await sleep(250);
    assert.ok(await condition(), label);
  }

  test("connects the vault that Obsidian knows", async () => {
    mkdirSync(`${vault}/.obsidian`, { recursive: true });
    mkdirSync(`${process.env.XDG_CONFIG_HOME}/obsidian`, { recursive: true });
    writeFileSync(
      `${process.env.XDG_CONFIG_HOME}/obsidian/obsidian.json`,
      JSON.stringify({ vaults: { a: { path: vault, ts: 1 } } }),
    );
    await goTo("Settings");
    await click("Integrations");
    await waitText("Save your transcripts and summaries as notes in your vault.");
    await click("Connect");
    await click(vault, { within: '[role="dialog"]' });
    await waitText("Disconnect");
    const settings = await app.invoke("get_settings");
    assert.equal(settings.obsidianVault, vault);
    assert.equal(settings.obsidianFolder, "Griska");
  });

  test("a transcription becomes a note, which opens and is only replaced when asked to", async () => {
    const id = await transcribed("Planning: #1");
    await until(() => notes().length === 1, "the note");
    const [name] = notes();
    assert.match(name, /^\d{4}-\d\d-\d\d Planning- -1\.md$/);
    assert.deepEqual(readdirSync(vault).sort(), [".obsidian", "Griska"], "nothing loose in the vault");
    const note = `${vault}/Griska/${name}`;
    const written = readFileSync(note, "utf8");
    assert.ok(written.startsWith('---\ntitle: "Planning: #1"\ndate: '), written);
    assert.ok(written.includes(`griska_id: "${id}"`), written);
    assert.match(written, /budget|planning|meeting/i);

    await click("Open in Obsidian");
    const opened = () => (existsSync(`${RUN}/opened`) ? readFileSync(`${RUN}/opened`, "utf8") : "");
    await until(() => opened().includes("obsidian://open?path="), "the address");
    assert.equal(decodeURIComponent(opened().trim().split("path=")[1]), note);

    writeFileSync(note, `${written}\nMine\n`);
    assert.deepEqual(await app.invoke("send_to_obsidian", { id, kind: "transcript", replace: false }), { status: "exists", renames: false });
    assert.ok(readFileSync(note, "utf8").endsWith("Mine\n"));
    assert.deepEqual(await app.invoke("send_to_obsidian", { id, kind: "transcript", replace: true }), { status: "sent" });
    assert.equal(readFileSync(note, "utf8"), written);

    const template = `${RUN}/Meeting.md`;
    writeFileSync(template, "**When**: {{date:YYYY}}\n\n{{transcript}}\n\n## Decisions\n");
    const settings = await app.invoke("get_settings");
    await app.invoke("save_settings", { settings: { ...settings, obsidianTemplate: template } });
    await app.invoke("send_to_obsidian", { id, kind: "transcript", replace: true });
    const followed = readFileSync(note, "utf8");
    assert.match(followed, /^---\ngriska_id: "[^"]+"\n---\n\*\*When\*\*: \d{4}\n\n\*\*\[0:0\d\] You:\*\* .+/);
    assert.ok(followed.endsWith("\n\n## Decisions\n"), followed);
  });

  test("waits for a vault that is away", async () => {
    renameSync(vault, `${vault}-away`);
    await transcribed("Away");
    await waitText("The Obsidian vault was not found.");
    assert.ok(!existsSync(vault), "the vault is not created");

    // Sending any other by hand shows that it is back.
    renameSync(`${vault}-away`, vault);
    const planning = (await recordings()).find(({ title }) => title === "Planning: #1");
    await app.invoke("send_to_obsidian", { id: planning.id, kind: "transcript", replace: true });
    await until(() => notes().length === 2, "the note that was waiting");

    renameSync(vault, `${vault}-away`);
    await transcribed("Away again");
    await waitText("The Obsidian vault was not found.");
    renameSync(`${vault}-away`, vault);
    await app.close();
    app = await openApp(process.env.APP);
    await until(() => notes().length === 3, "the note after opening again");

    const settings = await app.invoke("get_settings");
    await app.invoke("save_settings", { settings: { ...settings, obsidianVault: null } });
  });
});

describe("the welcome", () => {
  test("tests the devices, and does not come back once finished", async () => {
    const settings = await app.invoke("get_settings");
    await app.invoke("save_settings", { settings: { ...settings, onboarded: false } });
    await app.close();
    app = await openApp(process.env.APP);
    await waitText("Welcome to Griska", 30_000);
    await click("Continue");
    await waitText("Virtual_Microphone", 30_000);
    await waitText("Virtual_Speakers");
    const width = () => app.run(() => innerWidth);
    assert.ok((await width()) < 500, "a small window");
    const heard = (name) =>
      waitFor(
        app,
        (label) => document.querySelector(`section[aria-label="${label}"] [data-level]`)?.dataset.level > 20,
        { label: `sound in ${name}`, args: [name] },
      );
    const sound = Promise.all([play(SPEECH, "mic_feed"), play(TONE, "speakers")]);
    await heard("Microphone");
    await heard("System audio");
    await sound;
    await click("Continue");
    await waitText("All set");
    await click("Start using Griska");
    await waitText("Recent recordings");
    await waitFor(app, () => innerWidth >= 960, { label: "the size of the app" });

    await app.close();
    app = await openApp(process.env.APP);
    await waitText("Recent recordings", 30_000);
    assert.equal((await app.invoke("get_settings")).onboarded, true);
  });
});

describe("the pill", () => {
  test("records from the pill, stops there and says that it was saved", async () => {
    const settings = await app.invoke("get_settings");
    await app.invoke("save_settings", { settings: { ...settings, pillMode: "always" } });
    const label = () => app.run(() => window.__TAURI_INTERNALS__.metadata.currentWindow.label);
    const handles = await waitFor(app, () => true).then(async () => {
      for (let i = 0; i < 30; i += 1) {
        const all = await app.windows();
        if (all.length > 1) return all;
        await sleep(300);
      }
      throw new Error("the pill did not open");
    });
    const labels = {};
    for (const handle of handles) {
      await app.switchTo(handle);
      labels[await label()] = handle;
    }
    const { main, pill } = labels;
    await app.switchTo(main);
    const before = (await recordings()).length;

    await app.switchTo(pill);
    await click("Record");
    await sleep(2000);
    await click("Stop");
    await waitFor(app, () => document.body.innerText.includes("Recording saved"), { label: "saved in the pill" });

    await app.switchTo(main);
    assert.equal((await recordings()).length, before + 1);
    await waitText("was saved.");
  });

  test("standing, it fits in its window with a source turned off", async () => {
    const windows = {};
    for (const handle of await app.windows()) {
      await app.switchTo(handle);
      windows[await app.run(() => window.__TAURI_INTERNALS__.metadata.currentWindow.label)] = handle;
    }
    await app.switchTo(windows.main);
    const settings = await app.invoke("get_settings");
    await app.invoke("save_settings", { settings: { ...settings, pillPosition: "right" } });
    await sleep(1000);

    await app.switchTo(windows.pill);
    await click("Record");
    await waitFor(app, () => document.querySelector('button[aria-label="Turn off Microphone"]'));
    await sleep(1000);
    await click("Turn off Microphone");
    await click("Turn off System audio");
    await waitFor(app, () => document.querySelectorAll('button[aria-label^="Turn on"]').length === 2);
    const { height, room } = await app.run(() => {
      const controls = document.querySelector("main [inert] > div, main .grid > div");
      const closed = document.querySelector("main > div").getBoundingClientRect().height;
      return { height: closed - controls.clientHeight + controls.scrollHeight, room: innerHeight - 40 };
    });
    assert.ok(height <= room, `${height} in ${room}`);
    console.log(`pill: ${height} of ${room}`);
    await click("Stop");
    await waitFor(app, () => document.body.innerText.includes("Recording saved"), { label: "saved in the pill" });
    await app.switchTo(windows.main);
  });
});

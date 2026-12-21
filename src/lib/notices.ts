export type NoticeKind = "success" | "problem";

export type Notice = { id: number; kind: NoticeKind; message: string };

/** Shows a message. Without a kind, it is a problem. */
export type Notify = (message: string, kind?: NoticeKind) => void;

/** More would cover the screen. The oldest goes first. */
export const MAX_NOTICES = 3;
/** A problem stays until it is dismissed. */
export const SUCCESS_MS = 5000;

let lastId = 0;

export function addNotice(notices: Notice[], message: string, kind: NoticeKind): Notice[] {
  lastId += 1;
  return [...notices, { id: lastId, kind, message }].slice(-MAX_NOTICES);
}

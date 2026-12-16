type FileInfoProps = { rows: [label: string, value: string][] };

export function FileInfo({ rows }: FileInfoProps) {
  return (
    <section
      aria-labelledby="file-title"
      className="min-w-0 shrink grow basis-75 rounded-xl border border-line bg-surface-translucent px-4.5 pt-4 pb-1.5"
    >
      <h2 id="file-title" className="mb-1.5 text-lg font-bold">
        Arquivo
      </h2>
      <dl>
        {rows.map(([label, value]) => (
          <div
            key={label}
            className="flex justify-between gap-4 border-t border-line-subtle py-2.25 text-sm"
          >
            <dt className="text-muted">{label}</dt>
            <dd className="text-right break-all text-soft select-text">{value}</dd>
          </div>
        ))}
      </dl>
    </section>
  );
}

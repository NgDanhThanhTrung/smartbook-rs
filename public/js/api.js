export async function api(p, m, b) {
  const r = await fetch('/api' + p, {
    method: m || 'GET',
    headers: b ? { 'Content-Type': 'application/json' } : {},
    body: b ? JSON.stringify(b) : undefined,
  });
  const t = await r.text();
  let j;
  try { j = JSON.parse(t) } catch { j = { error: t } }
  if (!r.ok) throw new Error(j.error || j.message || ('Lỗi ' + r.status));
  return j;
}

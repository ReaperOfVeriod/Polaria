function normalize(value: string) {
  return value
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, ' ')
    .trim();
}

function editDistance(left: string, right: string, limit: number) {
  if (Math.abs(left.length - right.length) > limit) return limit + 1;
  let previous = Array.from({ length: right.length + 1 }, (_, index) => index);
  for (let row = 1; row <= left.length; row += 1) {
    const current = [row];
    let rowMinimum = row;
    for (let column = 1; column <= right.length; column += 1) {
      const cost = left[row - 1] === right[column - 1] ? 0 : 1;
      const value = Math.min(
        current[column - 1] + 1,
        previous[column] + 1,
        previous[column - 1] + cost,
      );
      current.push(value);
      rowMinimum = Math.min(rowMinimum, value);
    }
    if (rowMinimum > limit) return limit + 1;
    previous = current;
  }
  return previous[right.length];
}

function tokenScore(query: string, candidate: string): number | undefined {
  if (query === candidate) return 0;
  if (candidate.startsWith(query)) return 1 + (candidate.length - query.length) / 100;
  const substringIndex = candidate.indexOf(query);
  if (substringIndex >= 0) return 2 + substringIndex / 100;

  // Avoid noisy matches on very short terms while allowing common typos in
  // longer words (for example "strngth" → "strength").
  if (query.length < 4) return undefined;
  const distanceLimit = query.length >= 8 ? 2 : 1;
  const distance = editDistance(query, candidate, distanceLimit);
  return distance <= distanceLimit ? 3 + distance + Math.abs(candidate.length - query.length) / 100 : undefined;
}

/** Lower scores are closer matches. Every query word must match a field word. */
export function fuzzySearchScore(query: string, fields: string[]): number | undefined {
  const queryTokens = normalize(query).split(/\s+/).filter(Boolean);
  if (!queryTokens.length) return 0;
  const candidateTokens = fields.flatMap(field => normalize(field).split(/\s+/)).filter(Boolean);
  let total = 0;
  for (const token of queryTokens) {
    const scores = candidateTokens.map(candidate => tokenScore(token, candidate)).filter((score): score is number => score !== undefined);
    if (!scores.length) return undefined;
    total += Math.min(...scores);
  }
  return total;
}

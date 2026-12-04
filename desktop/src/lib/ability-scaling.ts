export type WikiAbilityDefinition = {
  wikiName?: string;
  wikiRevisionId?: string;
  inputs?: Array<Record<string, unknown>>;
  outputs?: Array<Record<string, unknown> | [string, Record<string, unknown>]>;
};

export type AbilityOutputValue = {
  label: string;
  value: string;
  numericValue: number;
};

function normalizedOutput(output: Record<string, unknown> | [string, Record<string, unknown>]): Record<string, unknown> {
  if (Array.isArray(output)) {
    const [label, fields] = output;
    return { ...fields, label };
  }
  return output;
}

function parseNumeric(value: unknown, fallback = 0): number {
  if (typeof value === 'number' && Number.isFinite(value)) return value;
  if (typeof value === 'string') {
    const parsed = Number(value);
    if (Number.isFinite(parsed)) return parsed;
  }
  return fallback;
}

function cleanLabel(value: unknown): string {
  return String(value ?? '')
    .replace(/\{\{#invoke:Tooltip\|full\|([^|}]+)\|[^}]+\}\}/g, '$1')
    .replace(/\[\[([^\]|]+)\|([^\]]+)\]\]/g, '$2')
    .replace(/\[\[([^\]]+)\]\]/g, '$1')
    .replace(/'''|''/g, '')
    .replace(/<[^>]*>/g, '')
    .trim();
}

function evaluateExpression(
  expression: string,
  variables: Record<string, number>,
): number | undefined {
  const stack: number[] = [];
  const pop = () => stack.pop();
  const binary = (operation: (left: number, right: number) => number) => {
    const right = pop();
    const left = pop();
    if (left === undefined || right === undefined) return false;
    const result = operation(left, right);
    if (!Number.isFinite(result)) return false;
    stack.push(result);
    return true;
  };

  for (const rawToken of expression.replaceAll('&gt;', '>').replaceAll('&lt;', '<').split(/\s+/).filter(Boolean)) {
    const token = rawToken.toUpperCase() === 'INF' ? 'Inf' : rawToken;
    const numeric = Number(token);
    if (token !== '' && Number.isFinite(numeric)) {
      stack.push(numeric);
      continue;
    }
    if (token === 'Inf') {
      stack.push(Number.MAX_VALUE);
      continue;
    }
    if (token === 'mulin' || token === 'addin') {
      // The Wiki uses `mulin` for percent-valued multiplier inputs and `addin`
      // for an additive input; both operate on the value already on the stack.
      const value = stack.pop();
      if (value === undefined) return undefined;
      stack.push(token === 'mulin' ? value / 100 : value);
      continue;
    }
    if (token === 'dupe') {
      const value = stack.at(-1);
      if (value === undefined) return undefined;
      stack.push(value);
      continue;
    }
    if (token === 'as%') {
      const value = pop();
      if (value === undefined) return undefined;
      stack.push(value / 100);
      continue;
    }
    if (token === 'floor' || token === 'ceil' || token === 'sqrt' || token === 'abs' || token === 'not' || token === 'tan' || token === 'atan' || token === 'round') {
      const value = pop();
      if (value === undefined) return undefined;
      const result = token === 'floor' ? Math.floor(value)
        : token === 'ceil' ? Math.ceil(value)
        : token === 'sqrt' ? Math.sqrt(value)
        : token === 'abs' ? Math.abs(value)
        : token === 'tan' ? Math.tan(value)
        : token === 'atan' ? Math.atan(value)
        : token === 'round' ? Math.round(value)
        : value === 0 ? 1 : 0;
      if (!Number.isFinite(result)) return undefined;
      stack.push(result);
      continue;
    }
    if (token === 'clamp') {
      const maximum = pop();
      const minimum = pop();
      const value = pop();
      if (maximum === undefined || minimum === undefined || value === undefined) return undefined;
      stack.push(Math.min(maximum, Math.max(minimum, value)));
      continue;
    }
    if (token === 'if') {
      const condition = pop();
      const whenFalse = pop();
      const whenTrue = pop();
      if (condition === undefined || whenFalse === undefined || whenTrue === undefined) return undefined;
      stack.push(condition !== 0 ? whenTrue : whenFalse);
      continue;
    }
    if (token === 'min' || token === 'max' || token === '+' || token === '-' || token === '*' || token === '/' || token === '//' || token === '^' || token === '%of' || token === '>' || token === '<' || token === '>=' || token === '<=' || token === '=' || token === '==' || token === '!=' || token === '~=' || token === 'and' || token === 'or') {
      const ok = binary((left, right) => {
        switch (token) {
          case 'min': return Math.min(left, right);
          case 'max': return Math.max(left, right);
          case '+': return left + right;
          case '-': return left - right;
          case '*': return left * right;
          case '/': return right === 0 ? NaN : left / right;
          case '//': return right === 0 ? NaN : Math.floor(left / right);
          case '^': return left ** right;
          case '%of': return left * right / 100;
          case '>': return Number(left > right);
          case '<': return Number(left < right);
          case '>=': return Number(left >= right);
          case '<=': return Number(left <= right);
          case '=':
          case '==': return Number(left === right);
          case '!=':
          case '~=': return Number(left !== right);
          case 'and': return Number(left !== 0 && right !== 0);
          case 'or': return Number(left !== 0 || right !== 0);
          default: return NaN;
        }
      });
      if (!ok) return undefined;
      continue;
    }
    const variable = variables[token] ?? variables[token.toUpperCase()];
    if (variable === undefined || !Number.isFinite(variable)) return undefined;
    stack.push(variable);
  }
  return stack.length === 1 ? stack[0] : undefined;
}

export function calculateAbilityOutputs(
  definition: WikiAbilityDefinition | undefined,
  stats: { strength: number; duration: number; range: number; efficiency: number },
  options: { infused?: boolean; activeAugmentNames?: string[] } = {},
): AbilityOutputValue[] {
  if (!definition?.outputs?.length) return [];
  const outputs = definition.outputs.map(normalizedOutput);
  const activeMods = new Set((options.activeAugmentNames ?? []).map(name => name.toUpperCase().replace(/[^A-Z0-9]/g, '')));
  const variables: Record<string, number> = {
    STR: stats.strength,
    DUR: stats.duration,
    RNG: stats.range,
    EFF: stats.efficiency,
    COST: Math.max(0.25, (200 - stats.efficiency) / 100),
    DRAIN: Math.max(0.25, (200 - stats.efficiency) / Math.max(1, stats.duration)),
    PI: Math.PI,
    EPSILON: 1e-9,
  };
  const falseInputs = new Set<string>();
  for (const input of definition.inputs ?? []) {
    const name = typeof input.name === 'string' ? input.name : '';
    if (!name) continue;
    const normalized = name.toUpperCase().replace(/[^A-Z0-9]/g, '');
    let value = parseNumeric(input.default ?? input.value ?? input.min, 0);
    if (input.type === 'checkbox') {
      value = input.value === 'checked' ? 1 : 0;
      if (activeMods.has(normalized)) value = 1;
      if (name.toUpperCase().includes('INFUSED') && options.infused) value = 1;
    }
    variables[name] = value;
    variables[normalized] = value;
    if (value === 0) falseInputs.add(name);
  }

  const values: Array<number | undefined> = Array(outputs.length);
  // Some Wiki formulas reference a named output that appears later in the
  // table, so resolve those dependencies over a few passes before rendering.
  for (let pass = 0; pass < outputs.length; pass += 1) {
    let resolvedAny = false;
    outputs.forEach((output, index) => {
      if (values[index] !== undefined) return;
      const expression = typeof output.expr === 'string' ? output.expr : '';
      const value = expression
        ? evaluateExpression(expression, variables)
        : (output.value === undefined ? undefined : parseNumeric(output.value, NaN));
      if (value === undefined || !Number.isFinite(value)) return;
      values[index] = value;
      if (typeof output.name === 'string' && output.name) variables[output.name] = value;
      resolvedAny = true;
    });
    if (!resolvedAny) break;
  }

  const rendered: AbilityOutputValue[] = [];
  outputs.forEach((output, index) => {
    const value = values[index];
    if (value === undefined) return;
    const expression = typeof output.expr === 'string' ? output.expr : '';
    const referencesDisabledInput = [...falseInputs].some(name => expression.split(/\s+/).includes(name));
    if (value === 0 && referencesDisabledInput) return;
    if (typeof output.style === 'string' && /display\s*:\s*none/i.test(output.style)) return;
    const label = cleanLabel(output.label);
    if (!label) return;
    const format = typeof output.fmt === 'string' ? output.fmt : '';
    const percentDigits = format.match(/^(\d+)%$/i);
    const percent = Boolean(percentDigits);
    const significantDigits = format.match(/^(\d+)(?:sig)?$/i);
    const decimalDigits = format.match(/(\d+)dec/i);
    const displayValue = percent ? value * 100 : value;
    const formattedValue = percent || decimalDigits
      ? displayValue.toFixed(Math.min(4, Number(percentDigits?.[1] ?? decimalDigits?.[1] ?? 0)))
      : significantDigits
        ? Number(displayValue.toPrecision(Math.max(1, Math.min(7, Number(significantDigits[1]))))).toString()
        : Number(displayValue.toPrecision(4)).toString();
    const suffix = typeof output.suff === 'string' ? output.suff : '';
    rendered.push({ label, value: `${formattedValue}${percent ? '%' : ''}${suffix}`, numericValue: displayValue });
  });
  return rendered;
}

// Rounds halves up like Django's floatformat; toFixed would show 6.85 as 6.8.
const oneDecimal = new Intl.NumberFormat('en-US', { minimumFractionDigits: 1, maximumFractionDigits: 1 });

export function grade(value: number | string | null): string {
    return value === null ? '—' : oneDecimal.format(Number(value));
}

export function date(value: string | null): string {
    return value === null ? '—' : value.split('-').reverse().join('/');
}

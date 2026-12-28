const whole = new Intl.NumberFormat('en-US', { style: 'currency', currency: 'USD', maximumFractionDigits: 0 });
const cents = new Intl.NumberFormat('en-US', { style: 'currency', currency: 'USD' });

/** "$45" or "$45.50". */
export const money = (amount: string) => (Number.isInteger(Number(amount)) ? whole : cents).format(Number(amount));

/** Always with cents: "$3.00". For small amounts that are compared, such as the cost of a pour. */
export const moneyWithCents = (amount: string) => cents.format(Number(amount));

/** "1 bottle", "2 bottles". */
export const count = (number: number, one: string, more = `${one}s`) => `${number} ${number === 1 ? one : more}`;

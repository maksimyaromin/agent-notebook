const discounts = new Map([
  ["SUMMER10", 10],
  ["WELCOME5", 5],
]);

export function discountPercent(code) {
  return discounts.get(code) ?? 0;
}

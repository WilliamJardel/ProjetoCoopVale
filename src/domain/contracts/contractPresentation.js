export function isNearExpiration(contract, today = new Date()) {
  if (contract.status === "Concluido") return false;
  const [year, month, day] = contract.end_date.split("-").map(Number);
  const endDate = Date.UTC(year, month - 1, day);
  const todayDate = Date.UTC(
    today.getFullYear(),
    today.getMonth(),
    today.getDate(),
  );
  return (endDate - todayDate) / 86_400_000 <= 30;
}

export function formatCurrency(cents) {
  if (cents === undefined || cents === null) return "R$ 0,00";
  return (cents / 100).toLocaleString("pt-BR", {
    style: "currency",
    currency: "BRL",
  });
}

export function formatDate(dateString) {
  if (!dateString) return "";
  const [year, month, day] = dateString.split("-");
  return `${day}/${month}/${year}`;
}

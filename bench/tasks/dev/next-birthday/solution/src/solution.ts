export interface Clock {
  nowMs(): number;
}

function isLeapYear(year: number): boolean {
  return (year % 4 === 0 && year % 100 !== 0) || year % 400 === 0;
}

function dayNumber(year: number, month: number, day: number): number {
  return Date.UTC(year, month - 1, day) / 86400000;
}

function birthdayDay(year: number, month: number, day: number): number {
  if (month === 2 && day === 29 && !isLeapYear(year)) {
    return dayNumber(year, 3, 1);
  }
  return dayNumber(year, month, day);
}

export function daysUntilBirthday(clock: Clock, birthDate: string): number {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(birthDate);
  if (!match) {
    throw new Error("invalid date");
  }
  const birthYear = Number(match[1]);
  const birthMonth = Number(match[2]);
  const birthDay = Number(match[3]);
  if (birthYear < 1900 || birthYear > 2100 || birthMonth < 1 || birthMonth > 12) {
    throw new Error("invalid date");
  }
  if (birthDay < 1 || birthDay > 31) {
    throw new Error("invalid date");
  }
  const check = new Date(Date.UTC(birthYear, birthMonth - 1, birthDay));
  if (
    check.getUTCFullYear() !== birthYear ||
    check.getUTCMonth() !== birthMonth - 1 ||
    check.getUTCDate() !== birthDay
  ) {
    throw new Error("invalid date");
  }
  const now = new Date(clock.nowMs());
  const todayYear = now.getUTCFullYear();
  const today = dayNumber(todayYear, now.getUTCMonth() + 1, now.getUTCDate());
  let target = birthdayDay(todayYear, birthMonth, birthDay);
  if (target < today) {
    target = birthdayDay(todayYear + 1, birthMonth, birthDay);
  }
  return Math.round(target - today);
}

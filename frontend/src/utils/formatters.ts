export const isoDatetimeToLocaleString = (isoDateString: string | null) => {
  if (isoDateString === null) {
    return '';
  }

  const date = new Date(isoDateString);
  return date.toLocaleString();
};

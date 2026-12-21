export type Row = { [key: string]: string | number | null };

export function query(rows: Row[], sql: string): Row[] {
  void rows;
  void sql;
  return [];
}

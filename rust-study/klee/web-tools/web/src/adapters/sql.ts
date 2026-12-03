export interface SqlTools {
  formatSql(input: string, dialect: string, indent: number, uppercase: boolean): string;
  validateSql(input: string, dialect: string): number;
}

let toolsPromise: Promise<SqlTools> | null = null;

export function loadSqlTools(): Promise<SqlTools> {
  if (!toolsPromise) {
    toolsPromise = import("../../../dist-wasm/sql/bundler/web_tools_sql_wasm.js").then(
      async (module) => {
        module.init();
        return {
          formatSql: module.formatSql,
          validateSql: module.validateSql,
        };
      },
    );
  }
  return toolsPromise;
}

export async function formatQuery(
  input: string,
  dialect: string,
  indent: number,
  uppercase: boolean,
  load: () => Promise<SqlTools> = loadSqlTools,
): Promise<string> {
  const tools = await load();
  return tools.formatSql(input, dialect, indent, uppercase);
}

export async function validateQuery(
  input: string,
  dialect: string,
  load: () => Promise<SqlTools> = loadSqlTools,
): Promise<number> {
  const tools = await load();
  return tools.validateSql(input, dialect);
}

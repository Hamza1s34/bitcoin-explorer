// A fresh worker owns each WASM instance. Termination discards its secret state.
self.onmessage = async ({ data }) => {
  try {
    const { default:init, run_tool } = await import(data.execution === 'calculation' ? './wasm/qbitcoin_tools_core.js' : './wasm/qbitcoin_local_tools.js');
    await init();
    const result = JSON.parse(run_tool(data.tool, JSON.stringify(data.input)));
    self.postMessage({ result });
  } catch (error) {
    const code = typeof error === 'string' && /^[a-z_]+$/.test(error) ? error : 'local_calculation_failed';
    self.postMessage({ error: code });
  } finally {
    self.close();
  }
};

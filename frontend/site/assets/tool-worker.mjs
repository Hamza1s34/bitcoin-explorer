// A fresh worker owns each WASM instance. Termination discards its secret state.
self.onmessage = async ({ data }) => {
  try {
    const name = data.execution === 'calculation' ? 'qbitcoin_tools_core' : 'qbitcoin_local_tools';
    const version = new URL(import.meta.url).searchParams.get('v') ?? '20261113-7';
    const { default:init, run_tool } = await import(`./wasm/${name}.js?v=${version}`);
    await init({module_or_path:new URL(`./wasm/${name}_bg.wasm?v=${version}`,import.meta.url)});
    const result = JSON.parse(run_tool(data.tool, JSON.stringify(data.input)));
    self.postMessage({ result });
  } catch (error) {
    const code = typeof error === 'string' && /^[a-z_]+$/.test(error) ? error : 'local_calculation_failed';
    self.postMessage({ error: code });
  } finally {
    self.close();
  }
};

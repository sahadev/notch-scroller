import { useEffect } from 'react';
import NotchWindow from './components/NotchWindow';
import { useTelemetryStore } from './stores/telemetryStore';

function App() {
  const { startServer } = useTelemetryStore();

  useEffect(() => {
    // Auto-start telemetry server on app launch
    startServer().catch(console.error);
  }, [startServer]);

  return (
    <div className="app">
      <NotchWindow />
    </div>
  );
}

export default App;

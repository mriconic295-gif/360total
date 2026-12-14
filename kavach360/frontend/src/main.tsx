import React from 'react';
import { createRoot } from 'react-dom/client';
import './style.css';
function App() {
  return <main><header><div className="mark">K</div><div><h1>KAVACH 360</h1><p>Unified Cybersecurity Platform · Milestone 1</p></div><span className="status">FOUNDATION</span></header>
    <section className="hero"><p className="eyebrow">DEFENSIVE SECURITY OPERATIONS</p><h2>One platform. Multiple layers of defense.</h2><p>Rust-powered security services with Supabase as the primary application backend.</p></section>
    <section className="grid">{[['Endpoint security','Agent enrollment and event pipeline'],['SIEM foundation','Normalized event ingestion'],['Detection engine','Starter deterministic rules'],['Control plane','Organizations, devices and policies'],['Offline readiness','Local-first agent architecture'],['AI roadmap','Pluggable local inference']].map(([a,b])=><article key={a}><h3>{a}</h3><p>{b}</p><small>MODULE FOUNDATION</small></article>)}</section>
    <footer>Security events are illustrative until real OS collectors and authenticated enrollment are implemented. No protection status is claimed by this dashboard.</footer>
  </main>
}

createRoot(document.getElementById('root')!).render(<React.StrictMode><App/></React.StrictMode>);

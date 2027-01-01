import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './App';
import { DilSaglayici } from './metin/baglam';
import './tema.css';

const kok = document.getElementById('kok');
if (!kok) throw new Error('#kok bulunamadı');
createRoot(kok).render(
  <StrictMode>
    <DilSaglayici>
      <App />
    </DilSaglayici>
  </StrictMode>,
);

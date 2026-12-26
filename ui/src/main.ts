import { mount } from 'svelte';
import './styles/tokens.css';
import './styles/base.css';
import './styles/motion.css';
import App from './App.svelte';

const target = document.getElementById('app');
if (!target) {
  throw new Error('Root element #app not found');
}

const app = mount(App, { target });

export default app;

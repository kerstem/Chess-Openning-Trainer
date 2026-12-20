// src/lib/stores/app.ts

import { writable, derived } from 'svelte/store';
import type { User, Repertoire } from '../api/tauri';


// Текущий выбранный пользователь
export const currentUser = writable<User | null>(null);

// Список всех пользователей
export const users = writable<User[]>([]);

// Список репертуаров текущего пользователя
export const repertoires = writable<Repertoire[]>([]);

// Текущий экран
export type Screen = 'home' | 'repertoires' | 'editor' | 'training' | 'analysis' | 'settings';
export const currentScreen = writable<Screen>('home');

// Текущий выбранный репертуар
export const currentRepertoire = writable<Repertoire | null>(null);
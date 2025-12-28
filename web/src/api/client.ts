const API_BASE = 'http://localhost:8080/api';

export const api = {
    scanLibrary: async () => {
        const response = await fetch(`${API_BASE}/scan`, { method: 'POST' });
        if (!response.ok) throw new Error('Scan failed');
        return response.json();
    },

    getLibrary: async () => {
        const response = await fetch(`${API_BASE}/library`);
        if (!response.ok) throw new Error('Fetch library failed');
        return response.json();
    },

    searchMovie: async (query: string) => {
        const response = await fetch(`${API_BASE}/search/movie?q=${encodeURIComponent(query)}`);
        if (!response.ok) throw new Error('Search failed');
        return response.json();
    }
};

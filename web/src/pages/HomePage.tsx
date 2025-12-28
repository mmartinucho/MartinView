import { useState } from 'react';
import { motion } from 'framer-motion';
import { Play, RefreshCw } from 'lucide-react';
import { api } from '../api/client';
import type { MediaItem } from '../types/api';
import MediaCard from '../components/MediaCard';

const HomePage = () => {
    const [library, setLibrary] = useState<MediaItem[]>([]);
    const [loading, setLoading] = useState(false);

    const scanLibrary = async () => {
        setLoading(true);
        try {
            const res: any = await api.scanLibrary();
            setLibrary(res.files || []);
        } catch (err) {
            console.error(err);
        } finally {
            setLoading(false);
        }
    };

    return (
        <div style={{ padding: 'var(--spacing-xl)' }}>
            {/* Hero Section Placeholder */}
            <motion.div
                initial={{ opacity: 0, y: 20 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.8 }}
                style={{
                    height: '60vh',
                    background: 'linear-gradient(to top, var(--bg-primary), transparent), url(https://image.tmdb.org/t/p/original/rSPw7tgCH9c6NqICZef4kZjFOQ5.jpg) center/cover',
                    borderRadius: '24px',
                    display: 'flex',
                    flexDirection: 'column',
                    justifyContent: 'flex-end',
                    padding: 'var(--spacing-xl)',
                    marginBottom: 'var(--spacing-xl)',
                    position: 'relative'
                }}
            >
                <h1 style={{
                    fontSize: '4rem',
                    fontWeight: 700,
                    margin: '0 0 var(--spacing-md) 0',
                    textShadow: '0 2px 10px rgba(0,0,0,0.5)'
                }}>
                    The Godfather
                </h1>

                <div style={{ display: 'flex', gap: 'var(--spacing-md)' }}>
                    <button className="glass focus-ring" style={{
                        padding: '12px 32px',
                        borderRadius: '12px',
                        border: 'none',
                        background: 'white',
                        color: 'black',
                        fontWeight: 600,
                        fontSize: '1.2rem',
                        display: 'flex',
                        alignItems: 'center',
                        gap: '8px',
                        cursor: 'pointer'
                    }}>
                        <Play size={24} fill="currentColor" /> Play
                    </button>

                    <button onClick={scanLibrary} disabled={loading} className="glass focus-ring" style={{
                        padding: '12px 32px',
                        borderRadius: '12px',
                        border: 'none',
                        color: 'white',
                        fontWeight: 600,
                        fontSize: '1.2rem',
                        display: 'flex',
                        alignItems: 'center',
                        gap: '8px',
                        cursor: 'pointer'
                    }}>
                        <RefreshCw size={24} className={loading ? 'spin' : ''} /> {loading ? 'Scanning...' : 'Scan Library'}
                    </button>
                </div>
            </motion.div>

            {/* Rows */}
            <h2 style={{ marginBottom: 'var(--spacing-md)' }}>Local Library ({library.length})</h2>

            {library.length === 0 ? (
                <div style={{ padding: '40px', textAlign: 'center', opacity: 0.5 }}>
                    No media found. Click "Scan Library" or check your path configuration.
                </div>
            ) : (
                <div style={{
                    display: 'flex',
                    gap: 'var(--spacing-md)',
                    overflowX: 'auto',
                    paddingBottom: '20px',
                    paddingLeft: '4px'
                }}>
                    {library.map((item, idx) => (
                        <MediaCard key={idx} item={item} />
                    ))}
                </div>
            )}

            <style>{`
        @keyframes spin { 100% { transform: rotate(360deg); } }
        .spin { animation: spin 1s linear infinite; }
      `}</style>
        </div>
    );
};

export default HomePage;

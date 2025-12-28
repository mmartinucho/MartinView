import { motion } from 'framer-motion';
import type { MediaItem } from '../types/api';

interface MediaCardProps {
    item: MediaItem;
}

const MediaCard = ({ item }: MediaCardProps) => {
    // Placeholder image generation
    const fallbackImage = `https://via.placeholder.com/300x450/1c1c1e/ffffff?text=${encodeURIComponent(item.title || item.name)}`;

    return (
        <motion.div
            className="focus-ring"
            whileHover={{ scale: 1.05, y: -5 }}
            style={{
                minWidth: '200px',
                height: '300px',
                borderRadius: '12px',
                overflow: 'hidden',
                position: 'relative',
                cursor: 'pointer',
                backgroundColor: 'var(--bg-tertiary)'
            }}
        >
            <img
                src={fallbackImage}
                alt={item.title || item.name}
                style={{ width: '100%', height: '100%', objectFit: 'cover' }}
            />

            <div className="glass" style={{
                position: 'absolute',
                bottom: 0,
                left: 0,
                right: 0,
                padding: '12px',
                transform: 'translateY(100%)',
                transition: 'transform 0.3s ease'
            }}>
                <h4 style={{ margin: 0, fontSize: '0.9rem' }}>{item.title || item.name}</h4>
                <div style={{ fontSize: '0.8rem', opacity: 0.7, marginTop: '4px' }}>
                    {item.year || 'Unknown Year'}
                </div>
            </div>

            <style>{`
                .focus-ring:hover .glass {
                    transform: translateY(0);
                }
            `}</style>
        </motion.div>
    );
};

export default MediaCard;

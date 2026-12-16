package org.novamp.media.ui

import android.net.Uri
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.ImageView
import android.widget.TextView
import androidx.recyclerview.widget.RecyclerView
import org.novamp.media.R
import org.novamp.media.data.PlaylistRecord
import org.novamp.media.model.FormatSupport
import org.novamp.media.model.MediaItemEntry
import org.novamp.media.model.MediaKind

class MediaListAdapter(
    private val onClick: (MediaItemEntry, Int) -> Unit,
    private val onLongClick: (MediaItemEntry) -> Unit,
) : RecyclerView.Adapter<MediaListAdapter.VH>() {
    private val items = ArrayList<MediaItemEntry>()

    fun submit(entries: List<MediaItemEntry>) {
        items.clear()
        items.addAll(entries)
        notifyDataSetChanged()
    }

    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH {
        val view = LayoutInflater.from(parent.context)
            .inflate(R.layout.item_media_entry, parent, false)
        return VH(view)
    }

    override fun onBindViewHolder(holder: VH, position: Int) {
        holder.bind(items[position], position, onClick, onLongClick)
    }

    override fun getItemCount(): Int = items.size

    class VH(view: View) : RecyclerView.ViewHolder(view) {
        private val ivThumb: ImageView = view.findViewById(R.id.ivThumb)
        private val tvTitle: TextView = view.findViewById(R.id.tvTitle)
        private val tvSubtitle: TextView = view.findViewById(R.id.tvSubtitle)
        private val tvDuration: TextView = view.findViewById(R.id.tvDuration)

        fun bind(
            item: MediaItemEntry,
            position: Int,
            onClick: (MediaItemEntry, Int) -> Unit,
            onLongClick: (MediaItemEntry) -> Unit,
        ) {
            tvTitle.text = item.title
            val format = FormatSupport.assess(item.mimeType, item.title)
            tvSubtitle.text = if (item.kind == MediaKind.AUDIO) {
                "${item.artist} · ${format.shortLabel}"
            } else {
                format.explanation.substringBefore(';')
            }
            tvDuration.text = if (item.durationMs > 0L) {
                FormatSupport.formatDurationMs(item.durationMs)
            } else {
                format.shortLabel
            }

            if (item.kind == MediaKind.AUDIO && !item.artworkUriString.isNullOrEmpty()) {
                ivThumb.setImageURI(Uri.parse(item.artworkUriString))
                if (ivThumb.drawable == null) {
                    ivThumb.setImageResource(R.drawable.ic_music)
                }
            } else {
                ivThumb.setImageResource(
                    if (item.kind == MediaKind.VIDEO) R.drawable.ic_video else R.drawable.ic_music,
                )
            }

            itemView.setOnClickListener { onClick(item, position) }
            itemView.setOnLongClickListener {
                onLongClick(item)
                true
            }
        }
    }
}

class PlaylistListAdapter(
    private val onClick: (PlaylistRecord) -> Unit,
    private val onLongClick: (PlaylistRecord) -> Unit,
) : RecyclerView.Adapter<PlaylistListAdapter.VH>() {
    private val items = ArrayList<PlaylistRecord>()

    fun submit(entries: List<PlaylistRecord>) {
        items.clear()
        items.addAll(entries)
        notifyDataSetChanged()
    }

    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH {
        val view = LayoutInflater.from(parent.context)
            .inflate(R.layout.item_playlist, parent, false)
        return VH(view)
    }

    override fun onBindViewHolder(holder: VH, position: Int) {
        holder.bind(items[position], onClick, onLongClick)
    }

    override fun getItemCount(): Int = items.size

    class VH(view: View) : RecyclerView.ViewHolder(view) {
        private val tvName: TextView = view.findViewById(R.id.tvPlaylistName)
        private val tvCount: TextView = view.findViewById(R.id.tvPlaylistCount)

        fun bind(
            record: PlaylistRecord,
            onClick: (PlaylistRecord) -> Unit,
            onLongClick: (PlaylistRecord) -> Unit,
        ) {
            tvName.text = record.name
            tvCount.text = itemView.context.getString(R.string.playlist_item_count, record.uris.size)
            itemView.setOnClickListener { onClick(record) }
            itemView.setOnLongClickListener {
                onLongClick(record)
                true
            }
        }
    }
}

# Navigable Streams — Navigable Waterways

WorldWideView Rust data-source package for `arcgis.0c1d1a54bb97.l0`.

ArcGIS FeatureServer layer 'Navigable Waterways' from 'NavigableStreams'. Indiana's navigable streams

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0c1d1a54bb97415f80f5601d180f3b0f
- Service: https://gisdata.in.gov/server/rest/services/Hosted/Navigable_Waterways_RO/FeatureServer
- Layer: `Navigable Waterways` (`esriGeometryPolyline`)
- Owner: `dnrgis_indnr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

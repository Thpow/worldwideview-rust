# Sample - USA Short-Term Weather Warnings — NOAA Severe Thunderstorm Warnings

WorldWideView Rust data-source package for `arcgis.e4fae351de85.l0`.

ArcGIS FeatureServer layer 'NOAA Severe Thunderstorm Warnings' from 'Sample - USA Short-Term Weather Warnings'. This SAMPLE Layer of the USA Short-Term Weather Warnings data feed contains continuously updated US weather warnings.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e4fae351de854847acbfc46426c7f6c3
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NOAA_short_term_warnings_Sampler/FeatureServer
- Layer: `NOAA Severe Thunderstorm Warnings` (`esriGeometryPolygon`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

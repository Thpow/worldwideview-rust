# Ps2208

WorldWideView Rust data-source package for `arcgis.c27ea13d5ecd.l1`.

ArcGIS FeatureServer layer 'PS2208' from 'DWH MDBC Restoration Portfolio Expedition Working Areas, 2021–2024 (for StoryMap)'. Feature layer showing locations of 2021–2024 Deepwater Horizon (DWH) Mesophotic and Deep Benthic Communities (MDBC) Restoration Portfolio field activities. Supports the Mesophotic and Deep Benthic Communities Expeditions StoryMap.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c27ea13d5ecd4c53aa7c5019fca5ab2b
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/MDBC_storymap_2021_2022_2023_expeditions/FeatureServer
- Layer: `PS2208` (`esriGeometryPolygon`)
- Owner: `claire.mullaney_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# QFD Tsunami Evacuation Zones — Tsunami LGA AEIP Data

WorldWideView Rust data-source package for `arcgis.c8cefa865c78.l0`.

ArcGIS FeatureServer layer 'Tsunami_LGA_AEIP_Data' from 'QFD Tsunami Evacuation Zones V2'. QFD Tsunami Evacuation Zones with AEIP data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c8cefa865c7849dabe1cd775e78523ae
- Service: https://services1.arcgis.com/vkTwD8kHw2woKBqV/arcgis/rest/services/Tsunami_LGA_AEIP_Data_V2/FeatureServer
- Layer: `Tsunami_LGA_AEIP_Data` (`esriGeometryPolygon`)
- Owner: `SDCCPlanning_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

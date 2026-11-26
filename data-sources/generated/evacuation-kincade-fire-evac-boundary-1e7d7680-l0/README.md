# Evacuation Kincade Fire — evac boundary

WorldWideView Rust data-source package for `arcgis.1e7d7680417b.l0`.

ArcGIS FeatureServer layer 'evac_boundary' from 'Evacuation_Kincade_Fire'. Evacuation zone for Kincade fire.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1e7d7680417b49329292de7ea0d0b6fe
- Service: https://services1.arcgis.com/P5Mv5GY5S66M8Z1Q/arcgis/rest/services/Evacuation_Kincade_Fire/FeatureServer
- Layer: `evac_boundary` (`esriGeometryPolygon`)
- Owner: `eocgisfc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

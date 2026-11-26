# Utilities Fire Threat Areas — Tier 3 - Extreme

WorldWideView Rust data-source package for `arcgis.5a0aac0357c6.l0`.

ArcGIS FeatureServer layer 'Tier 3 - Extreme' from 'Utilities Fire Threat Areas'. California Public Utilities Commission statewide features identifying areas where there is increased risk for Utility associated wildfires.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5a0aac0357c64ec48a6dc42e1a6bc3ca
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/CPUC_Fire_Threat_Areas/FeatureServer
- Layer: `Tier 3 - Extreme` (`esriGeometryPolygon`)
- Owner: `CA_Office_of_Emergency_Services_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

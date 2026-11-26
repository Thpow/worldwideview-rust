# Drought Monitor

WorldWideView Rust data-source package for `arcgis.25ad7816aae9.l0`.

ArcGIS FeatureServer layer 'Drought_Monitor' from 'Drought Monitor'. March 2023 Data from National Drought Mitigation Center (NDMC), the U.S. Department of Agriculture (USDA) and the National Oceanic and Atmospheric Administration (NOAA).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=25ad7816aae942629c519d01f5dd0bed
- Service: https://services4.arcgis.com/upfudMIVUts0FoDf/arcgis/rest/services/Drought_Monitor/FeatureServer
- Layer: `Drought_Monitor` (`esriGeometryPolygon`)
- Owner: `Madeline_Port23`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

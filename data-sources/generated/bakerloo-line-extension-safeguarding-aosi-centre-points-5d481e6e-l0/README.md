# Bakerloo Line Extension Safeguarding — AOSI Centre Points

WorldWideView Rust data-source package for `arcgis.5d481e6e7cd8.l0`.

ArcGIS FeatureServer layer 'AOSI_Centre_Points' from 'Bakerloo Line Extension Safeguarding'. Bakerloo Line Extension Safeguarding Consultation App data Limits of Safeguarding, Areas of Surface Interest (stations, vent shafts, stabling), Areas of sub-surface interest (tunnels)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5d481e6e7cd84381ab4fd46769a16798
- Service: https://services1.arcgis.com/YswvgzOodUvqkoCN/arcgis/rest/services/BLE_AGOL_Data/FeatureServer
- Layer: `AOSI_Centre_Points` (`esriGeometryPoint`)
- Owner: `TfL_Engineering_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

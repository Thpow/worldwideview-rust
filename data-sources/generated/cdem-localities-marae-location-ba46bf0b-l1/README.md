# CDEM Localities — Marae Location (NRC admin)

WorldWideView Rust data-source package for `arcgis.ba46bf0b1c5a.l1`.

ArcGIS FeatureServer layer 'Marae Location' from 'CDEM_Localities'. Datasets relevant to Tsunami Evacuations. Maraes, Schools, Tracks, Highways, Roads, Rail, Towns, Bays

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ba46bf0b1c5a494db1f27f1d79ac9ad8
- Service: https://services2.arcgis.com/J8errK5dyxu7Xjf7/arcgis/rest/services/CDEM_Localities/FeatureServer
- Layer: `Marae Location` (`esriGeometryPoint`)
- Owner: `NRC_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

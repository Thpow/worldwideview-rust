# Electrical Substations

WorldWideView Rust data-source package for `arcgis.08134acb47c2.l0`.

ArcGIS FeatureServer layer 'Substations' from 'Electrical Substations'. Location of electrical grid substations. This layer may not contain all substations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=08134acb47c242ce865f262f9712f0fd
- Service: https://services8.arcgis.com/aCyQID5qQcyrJMm2/arcgis/rest/services/Electrical_Substations/FeatureServer
- Layer: `Substations` (`esriGeometryPoint`)
- Owner: `WRMDGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

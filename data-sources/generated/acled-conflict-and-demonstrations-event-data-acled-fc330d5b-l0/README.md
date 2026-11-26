# ACLED Conflict and Demonstrations Event Data — ACLED (GIS Unocha)

WorldWideView Rust data-source package for `arcgis.fc330d5b3cc6.l0`.

ArcGIS FeatureServer layer 'ACLED' from 'ACLED Conflict and Demonstrations Event Data'. Monthly data on political violence and demonstrations at the subnational level across the world.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fc330d5b3cc6430a89bac44fa5193f84
- Service: https://services8.arcgis.com/xu983xJB6fIDCjpX/arcgis/rest/services/ACLED/FeatureServer
- Layer: `ACLED` (`esriGeometryPoint`)
- Owner: `GIS_UNOCHA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

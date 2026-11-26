# Monitoring Trends in Burn Severity in the Conterminous U.S. — Burned Area Boundaries (All Years)

WorldWideView Rust data-source package for `arcgis.d81cf377558c.l0`.

ArcGIS FeatureServer layer 'Burned Area Boundaries (All Years)' from 'Monitoring Trends in Burn Severity in the Conterminous U.S.'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the U.S. Forest Service, displays severity as unburned to low, low, moderate, high, and increased greenness (increased post-fire vegetation response). This layer is checked weekly for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d81cf377558c4de1b002707c47dcefa6
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/EDW_MTBS_v1/FeatureServer
- Layer: `Burned Area Boundaries (All Years)` (`esriGeometryPolygon`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

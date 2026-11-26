# California Gulch EPA Operational Units

WorldWideView Rust data-source package for `arcgis.80ecee64bc69.l0`.

ArcGIS FeatureServer layer 'EPA_Operational_Units' from 'California Gulch EPA Operational Units'. A summary of all EPA Operational Units (except OU 12), both active and deleted, for the California Gulch Superfund Site in Lake County, Colorado.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=80ecee64bc6946c3a1904b6e315e2327
- Service: https://services1.arcgis.com/38PTfoP8IjlBsxZN/arcgis/rest/services/EPA_Operational_Units/FeatureServer
- Layer: `EPA_Operational_Units` (`esriGeometryPolygon`)
- Owner: `Appraiser2018`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

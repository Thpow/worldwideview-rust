# AdminBorder

WorldWideView Rust data-source package for `arcgis.3db9c26cbb41.l0`.

ArcGIS FeatureServer layer 'AdminBorder' from 'Tropical Cyclone Maximum Intensity 1851-2012'. Tropical cyclone maximum intensity was derived from 1851 to 2012 for systems that reached at least tropical storm strength.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3db9c26cbb414d099b830f7ac3b3fbaa
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Hurricane_Activity_1851_to_2012/FeatureServer
- Layer: `AdminBorder` (`esriGeometryPolyline`)
- Owner: `ncei_cds_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

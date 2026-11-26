# Crime

WorldWideView Rust data-source package for `arcgis.f6921c5b12e6.l0`.

ArcGIS FeatureServer layer 'Crime' from 'Crime'. Points that represent crimes that have occurred in HRM within the last 7 days. Includes the type of crime, the date of the crime and the general location

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f6921c5b12e64d17b5cd173cafb23677
- Service: https://services2.arcgis.com/11XBiaBYA9Ep0yNJ/arcgis/rest/services/Crime/FeatureServer
- Layer: `Crime` (`esriGeometryPoint`)
- Owner: `opendata_HRM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

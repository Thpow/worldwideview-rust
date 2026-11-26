# Cases public — Reporting Areas

WorldWideView Rust data-source package for `arcgis.4e5d9c3084b3.l0`.

ArcGIS FeatureServer layer 'Reporting Areas' from 'Cases_public'. A feature layer view used in the Community Impact Dashboard to view all case information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4e5d9c3084b3435f9df15c72a992c8f4
- Service: https://services6.arcgis.com/Lpf5uekGKCMMIEUK/arcgis/rest/services/Cases_public/FeatureServer
- Layer: `Reporting Areas` (`esriGeometryPolygon`)
- Owner: `ds_hhsgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

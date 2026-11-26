# Cases — Reporting Areas

WorldWideView Rust data-source package for `arcgis.39ae32c5cae2.l0`.

ArcGIS FeatureServer layer 'Reporting Areas' from 'Cases'. A feature layer used to store the number of COVID-19 cases.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=39ae32c5cae24765a9998e11bb740b1c
- Service: https://services6.arcgis.com/Lpf5uekGKCMMIEUK/arcgis/rest/services/Cases/FeatureServer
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

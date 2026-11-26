# COVID Cases Production View — COVID19 Cases

WorldWideView Rust data-source package for `arcgis.e91bc720de59.l0`.

ArcGIS FeatureServer layer 'COVID19_Cases' from 'COVID_Cases_Production_View'. Web service tabulating up-to-date data on COVID-19 cases in Montana counties. NO LONGER UPDATED AFTER 5/5/2023

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e91bc720de594e5686ceb3465aa8a2f2
- Service: https://services.arcgis.com/qnjIrwR8z5Izc0ij/arcgis/rest/services/COVID_Cases_Production_View/FeatureServer
- Layer: `COVID19_Cases` (`esriGeometryPolygon`)
- Owner: `MT_COVID19GISResponse`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

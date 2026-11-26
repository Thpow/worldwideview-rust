# Stations: Stations

WorldWideView Rust data-source package for `arcgis.917ddc70dc6e.l0`.

ArcGIS FeatureServer layer 'Stations' from 'Stations'. St. Louis County's police, fire, and EMS stations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=917ddc70dc6e423b9c361d96d19859af
- Service: https://services3.arcgis.com/PBz5hDp35DPCX9Xs/arcgis/rest/services/Stations/FeatureServer
- Layer: `Stations` (`esriGeometryPoint`)
- Owner: `GoodmanM@stlouiscountymn.gov_slcgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

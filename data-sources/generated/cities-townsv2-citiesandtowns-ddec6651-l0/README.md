# Cities TownsV2 — Cities And Towns

WorldWideView Rust data-source package for `arcgis.ddec6651c4d7.l0`.

ArcGIS FeatureServer layer 'CitiesAndTowns' from 'Cities_TownsV2'. Data Source: US Census - Tiger Files - 2010 Census Cities and towns are a combination of county subdivisions and and NYC Public Use Microdata Areas (PUMAs). PUMAs are statistical geographic areas defined for the dissemination of Public Use Microda

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ddec6651c4d740bab4e4275cc6e2590e
- Service: https://services8.arcgis.com/kHNnQD79LvY0XnKy/arcgis/rest/services/Cities_TownsV2/FeatureServer
- Layer: `CitiesAndTowns` (`esriGeometryPolygon`)
- Owner: `Cogent_NYSLA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

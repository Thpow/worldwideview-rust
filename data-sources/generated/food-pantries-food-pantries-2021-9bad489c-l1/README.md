# Food Pantries — Food Pantries 2021

WorldWideView Rust data-source package for `arcgis.9bad489ca4dc.l1`.

ArcGIS FeatureServer layer 'Food_Pantries_2021' from 'Food Pantries'. Food pantry locations in Boston. Source: Greater Boston Food Bank, September 2021

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9bad489ca4dc4d6482cd2e260a44ba6f
- Service: https://services.arcgis.com/sFnw0xNflSi8J0uh/arcgis/rest/services/Food_Pantries/FeatureServer
- Layer: `Food_Pantries_2021` (`esriGeometryPoint`)
- Owner: `153797_boston`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# DC Food Deserts VF — Metro Stations DC

WorldWideView Rust data-source package for `arcgis.5bfbd24ecdf7.l18`.

ArcGIS FeatureServer layer 'Metro_Stations_DC' from 'DC Food Deserts_VF_WFL1'. Map showing grocery store locations and food deserts in Washington, DC. Final project for JHU Spatial Analytics

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5bfbd24ecdf74ab2a009bd1024b65d20
- Service: https://services1.arcgis.com/0MSEUqKaxRlEPj5g/arcgis/rest/services/DC_Food_Deserts_VF_WFL1/FeatureServer
- Layer: `Metro_Stations_DC` (`esriGeometryPoint`)
- Owner: `vflecke1_GISandData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

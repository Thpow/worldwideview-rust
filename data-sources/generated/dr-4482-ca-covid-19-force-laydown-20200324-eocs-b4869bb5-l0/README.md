# EOCs

WorldWideView Rust data-source package for `arcgis.b4869bb5a248.l0`.

ArcGIS FeatureServer layer 'EOCs' from 'DR_4482_CA_COVID_19_Force_Laydown_20200324'. DR-4482-CA (Covid-19) Force Laydown Layers

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b4869bb5a248449ba8760f9ec45bac7c
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/DR_4482_CA_COVID_19_Force_Laydown_20200324/FeatureServer
- Layer: `EOCs` (`esriGeometryPoint`)
- Owner: `FEMA_Region9_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

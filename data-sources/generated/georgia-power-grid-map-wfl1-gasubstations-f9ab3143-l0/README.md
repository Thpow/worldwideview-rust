# Georgia Power Grid Map — GA Substations

WorldWideView Rust data-source package for `arcgis.f9ab31434cfb.l0`.

ArcGIS FeatureServer layer 'GASubstations' from 'Georgia Power Grid Map_WFL1'. A map showing the transmission power lines, substations and power plants in Georgia. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f9ab31434cfb49ca86fb2217dbb9bc4a
- Service: https://services2.arcgis.com/I9cUOJUZvdGAJncI/arcgis/rest/services/Georgia_Power_Grid_Map_WFL1/FeatureServer
- Layer: `GASubstations` (`esriGeometryPoint`)
- Owner: `amungroo3_gtmaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

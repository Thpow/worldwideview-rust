# San Francisco transit stops planned — SF Transit Stops Planned

WorldWideView Rust data-source package for `arcgis.ff09cad7e4c3.l0`.

ArcGIS FeatureServer layer 'SF_Transit_Stops_Planned' from 'San Francisco transit stops planned'. Transit stops (BART, Caltrain, Muni Metro) of San Francisco which are planned (fictitious)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ff09cad7e4c34c3286404e246d2f440c
- Service: https://services2.arcgis.com/cFEFS0EWrhfDeVw9/arcgis/rest/services/FP__3857__US_SanFrancisco__Transit_stops_planned/FeatureServer
- Layer: `SF_Transit_Stops_Planned` (`esriGeometryPoint`)
- Owner: `scene_viewer`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

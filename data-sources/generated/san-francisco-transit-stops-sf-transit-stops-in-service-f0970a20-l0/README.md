# San Francisco transit stops — SF Transit Stops In Service

WorldWideView Rust data-source package for `arcgis.f0970a20dc6b.l0`.

ArcGIS FeatureServer layer 'SF_Transit_Stops_In_Service' from 'San Francisco transit stops'. Transit stops (BART, Caltrain, Muni Metro) of San Francisco which are in service

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f0970a20dc6b4e69b15aac529f817094
- Service: https://services2.arcgis.com/cFEFS0EWrhfDeVw9/arcgis/rest/services/FP__3857__US_SanFrancisco__Transit_stops_in_service/FeatureServer
- Layer: `SF_Transit_Stops_In_Service` (`esriGeometryPoint`)
- Owner: `scene_viewer`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

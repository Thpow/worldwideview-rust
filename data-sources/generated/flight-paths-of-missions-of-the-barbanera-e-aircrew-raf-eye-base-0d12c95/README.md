# Flight Paths of Missions of the Barbanera E Aircrew — RAF Eye Base

WorldWideView Rust data-source package for `arcgis.0d12c952fd7a.l0`.

ArcGIS FeatureServer layer 'RAF_Eye_Base' from 'Flight Paths of Missions of the Barbanera E Aircrew'. This map contains flight paths of the Barbanera E Aircrew of the 849th Squadron of the 490th Bombardment Group of the USAAF in WWII. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0d12c952fd7a4e4ca1be54fea18bde17
- Service: https://services1.arcgis.com/cTNi34MxOdcfum3A/arcgis/rest/services/Flight_Paths_of_Missions_of_the_Barbanera_E_Aircrew/FeatureServer
- Layer: `RAF_Eye_Base` (`esriGeometryPoint`)
- Owner: `RESM545_eab00044`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

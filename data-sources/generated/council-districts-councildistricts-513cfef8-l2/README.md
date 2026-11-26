# Council Districts: CouncilDistricts

WorldWideView Rust data-source package for `arcgis.513cfef832df.l2`.

ArcGIS FeatureServer layer 'CouncilDistricts' from 'Council Districts'. The City of San Antonio dataset defines the area of the City Council Districts. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=513cfef832df4b7489a2df499972401f
- Service: https://services.arcgis.com/g1fRTDLeMgspWrYp/arcgis/rest/services/CouncilDistricts/FeatureServer
- Layer: `CouncilDistricts` (`esriGeometryPolygon`)
- Owner: `CoSAGIS_Opendata`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

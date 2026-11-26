# S USA Research Station Boundaries

WorldWideView Rust data-source package for `arcgis.71e8d4b74306.l0`.

ArcGIS FeatureServer layer 'S_USA_ResearchStationBoundaries' from 'USA_ResearchStationBoundaries'. These data describe the administrative area boundaries for Research Stations in the U.S. Forest Service's Research & Development organization. The purpose of these data is to provide display, identification, and analysis tools for determining current boundary information for Forest Service employees and the public.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=71e8d4b7430645b6a7763d1214fa2407
- Service: https://services.arcgis.com/hRUr1F8lE8Jq2uJo/arcgis/rest/services/S_USA_ResearchStationBoundaries/FeatureServer
- Layer: `S_USA_ResearchStationBoundaries` (`esriGeometryPolygon`)
- Owner: `pau13939@esri.com_esrifederal`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

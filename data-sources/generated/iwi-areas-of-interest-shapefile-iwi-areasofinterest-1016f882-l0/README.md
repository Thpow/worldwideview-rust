# Shapefile Iwi Areas Of Interest

WorldWideView Rust data-source package for `arcgis.1016f88251c5.l0`.

ArcGIS FeatureServer layer 'Shapefile_Iwi_AreasOfInterest' from 'Iwi Areas of Interest'. Areas of Interest of iwi identified in the Māori Fisheries Act 2004, and those iwi/hapū that have begun the process of negotiating settlement of their historical Treaty of Waitangi claims and are listed on Te Kāhui Māngai (https://www.tkm.govt.nz ). NOTE, these shapefiles were created by tracing over the borderlines in georeferenced images created 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1016f88251c5402291c1aa5020aab02d
- Service: https://services2.arcgis.com/97skzKG31fDSvRnN/arcgis/rest/services/Shapefile_Iwi_AreasOfInterest/FeatureServer
- Layer: `Shapefile_Iwi_AreasOfInterest` (`esriGeometryPolygon`)
- Owner: `tpkmaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

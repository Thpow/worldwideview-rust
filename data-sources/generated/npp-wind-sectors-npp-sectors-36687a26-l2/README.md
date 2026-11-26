# NPP Wind Sectors — NPP Sectors

WorldWideView Rust data-source package for `arcgis.36687a2655f0.l2`.

ArcGIS FeatureServer layer 'NPP_Sectors' from 'NPP Wind Sectors'. These sectors are approximately 11.25 degrees from each side of a cardinal wind direction at a distance of 0-2, 2-5, and 5-10 miles from the nuclear power reactor(s). The center points were taken from the Operating Power Reactor Site layer available at https://gis.fema.gov/arcgis/rest/services/Partner/Operating_Nuclear_Power_Plant_Sites/FeatureServ

- ArcGIS item: https://www.arcgis.com/home/item.html?id=36687a2655f048fbbc884f4b6f12cfe8
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/NPP_Wind_Sectors/FeatureServer
- Layer: `NPP_Sectors` (`esriGeometryPolygon`)
- Owner: `FEMA_HQ_Preparedness_REPP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# AIS Target Trawler Footprint 2009 2024

WorldWideView Rust data-source package for `arcgis.f95b2c70c55b.l0`.

ArcGIS FeatureServer layer 'AIS Target Trawler Footprint 2009_2024' from 'AIS Target Trawler Footprint 2009 _2024'. With the raw AIS point data integrated into GIS and clipped to the AOI, I then created line data showing the paths of each vessel over time. These lines were drawn using the date and time of each point and were separated based on vessel. The line data also carried forward the information from each point including navigational status code and speed 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f95b2c70c55b4a588e85148d7e7737e2
- Service: https://services5.arcgis.com/eSXoLiqNRkXxg5Am/arcgis/rest/services/AIS_Target_Trawler_Footprint_2009__2024/FeatureServer
- Layer: `AIS Target Trawler Footprint 2009_2024` (`esriGeometryPolygon`)
- Owner: `pacific_wild`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

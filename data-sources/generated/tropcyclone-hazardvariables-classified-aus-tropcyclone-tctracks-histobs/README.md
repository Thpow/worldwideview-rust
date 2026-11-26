# tropcyclone hazardvariables classified aus

WorldWideView Rust data-source package for `arcgis.993f72ffa151.l0`.

ArcGIS FeatureServer layer 'tropcyclone_tctracks__histobs__1981_2022__aus' from 'tropcyclone_hazardvariables_classified_aus'. This feature service contains data for tropical cyclone hazard variables and has been created through a process to classify input NetCDF and shapefile data into classes and then converted from raster to polygon. The original NetCDF and shapefile data is available on the ACS data catalogue.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=993f72ffa151464d835d999b5e6bc2f9
- Service: https://services-ap1.arcgis.com/Xoz8Es66HpfM8jP9/arcgis/rest/services/tropcyclone_hazardvariables_classified_aus/FeatureServer
- Layer: `tropcyclone_tctracks__histobs__1981_2022__aus` (`esriGeometryPolyline`)
- Owner: `ACS_ServiceAccount`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

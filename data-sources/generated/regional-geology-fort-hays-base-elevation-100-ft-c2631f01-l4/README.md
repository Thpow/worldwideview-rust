# Regional Geology — Fort Hays Base Elevation 100 Ft

WorldWideView Rust data-source package for `arcgis.c2631f0194ac.l4`.

ArcGIS FeatureServer layer 'Fort Hays Base Elevation 100 Ft' from 'Regional Geology'. This data layer shows various regional geology layers in Kansas. It includes data such as topography, isopach, tops, and base elevations. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c2631f0194ac412b9388fc319f0aea17
- Service: https://services2.arcgis.com/ZOdjAzAQ2B0f85zi/arcgis/rest/services/Regional_Geology_WFL1/FeatureServer
- Layer: `Fort Hays Base Elevation 100 Ft` (`esriGeometryPolyline`)
- Owner: `KS_Geological_Survey`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

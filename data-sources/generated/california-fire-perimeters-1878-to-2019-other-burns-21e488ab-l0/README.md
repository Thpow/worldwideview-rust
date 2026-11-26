# Other burns (CA Office of Emergency Services GIS)

WorldWideView Rust data-source package for `arcgis.21e488aba116.l0`.

ArcGIS FeatureServer layer 'Other burns' from 'California Fire Perimeters - 1878 to 2019'. This layer contains the fire perimeters from the previous calendar year, and those dating back to 1878, for California. Perimeters are sourced from the Fire and Resource Assessment Program (FRAP) and are updated after the end of each calendar year.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=21e488aba11644779db3f3791c547944
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/California_Fire_Perimeters_1878_2019/FeatureServer
- Layer: `Other burns` (`esriGeometryPolygon`)
- Owner: `CA_Office_of_Emergency_Services_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

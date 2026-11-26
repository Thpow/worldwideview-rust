# Waikato Tsunami Data — HAZ Tsunami Inundation ZONES

WorldWideView Rust data-source package for `arcgis.1b68c838fa4c.l28`.

ArcGIS FeatureServer layer 'HAZ_TSUNAMI_INUNDATION_ZONES' from 'Waikato Tsunami Data'. A data set containing Waikato Tsunami inundation zone and Tsunami safe zone data as at Dec 2022

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1b68c838fa4c44e8afa61857c7ada754
- Service: https://services.arcgis.com/2bzQ0Ix3iO7MItUa/arcgis/rest/services/WAIKATO_HAZ_TSUNAMI_DATA_Apr_2021/FeatureServer
- Layer: `HAZ_TSUNAMI_INUNDATION_ZONES` (`esriGeometryPolygon`)
- Owner: `WaikatoRegionalCouncil`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

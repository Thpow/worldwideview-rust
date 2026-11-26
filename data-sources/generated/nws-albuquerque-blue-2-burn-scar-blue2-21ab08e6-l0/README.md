# NWS Albuquerque - Blue 2 Burn Scar — Blue2

WorldWideView Rust data-source package for `arcgis.21ab08e6a842.l0`.

ArcGIS FeatureServer layer 'Blue2' from 'NWS Albuquerque - Blue 2 Burn Scar'. This is the wildfire perimeter of the Blue 2 wildfire located northwest of Ruidoso, NM. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=21ab08e6a8424adaa461c9dd6e9e4a6c
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Blue2/FeatureServer
- Layer: `Blue2` (`esriGeometryPolygon`)
- Owner: `NWS.ABQ_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

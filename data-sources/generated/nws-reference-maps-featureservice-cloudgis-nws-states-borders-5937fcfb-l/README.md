# NWS Reference Maps - Feature Service (CloudGIS) — NWS States Borders

WorldWideView Rust data-source package for `arcgis.5937fcfb550a.l3`.

ArcGIS FeatureServer layer 'NWS States Borders' from 'NWS Reference Maps - FeatureService (CloudGIS) '. The Advanced Weather Interactive Processing System (AWIPS) uses shapefiles for base maps in the system. These shapefiles contain boundaries of areas used by NWS for forecasts and warnings as well as map backgrounds.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5937fcfb550a4374b41a474522285ecc
- Service: https://mapservices.weather.noaa.gov/static/rest/services/nws_reference_maps/nws_reference_map/FeatureServer
- Layer: `NWS States Borders` (`esriGeometryPolygon`)
- Owner: `NWS.IDP.GIS_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

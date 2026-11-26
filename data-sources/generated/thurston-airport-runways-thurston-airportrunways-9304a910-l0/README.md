# Thurston Airport Runways

WorldWideView Rust data-source package for `arcgis.9304a9102d1e.l0`.

ArcGIS FeatureServer layer 'Thurston_AirportRunways' from 'Thurston Airport Runways'. This layer mainly shows the airplane runways of Olympia Municipal Airport, owned by the Port of Olympia, and other known runways in Thurston County. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9304a9102d1e47e2805db72fc3280b34
- Service: https://tconline.co.thurston.wa.us/server/rest/services/ThurstonExt/Thurston_AirportRunways/FeatureServer
- Layer: `Thurston_AirportRunways` (`esriGeometryPolygon`)
- Owner: `Thurston_GeoData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

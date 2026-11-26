# Onshore Hurricane Strikes (EPA 2022)

WorldWideView Rust data-source package for `arcgis.aa3248de6a1a.l0`.

ArcGIS FeatureServer layer 'IBTrACS.NA_and_EP_onshore_1900_2022_hurricanes' from 'Onshore Hurricane Strikes (EPA 2022)'. Shows the storm path of landfalling hurricanes from 1900 to 2022. This is an embedded component of the Storm Surge Map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aa3248de6a1a42ff8729e55513bff36f
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/us_hurricane_tracks_1900/FeatureServer
- Layer: `IBTrACS.NA_and_EP_onshore_1900_2022_hurricanes` (`esriGeometryPolyline`)
- Owner: `ggray_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

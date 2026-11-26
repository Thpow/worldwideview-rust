# MPD Event Road Restrictions — Traffic Closures

WorldWideView Rust data-source package for `arcgis.73757912c634.l16`.

ArcGIS FeatureServer layer 'Traffic Closures' from 'MPD Event Road Restrictions'. Running list of MPD road closures for events occurring in DC. Last updated on 03/06/2024 for the 2024 State of the Union Address March 7th from the road closures posted by US Capitol Police: https://www.uscp.gov/media-center/press-releases/2024-state-union-road-closures

- ArcGIS item: https://www.arcgis.com/home/item.html?id=73757912c6344c17932b535fd0b0f2ec
- Service: https://services.arcgis.com/neT9SoYxizqTHZPH/arcgis/rest/services/MPD_Event_Road_Closures/FeatureServer
- Layer: `Traffic Closures` (`esriGeometryPolyline`)
- Owner: `Timothy.Hutchison@dc.gov_DCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

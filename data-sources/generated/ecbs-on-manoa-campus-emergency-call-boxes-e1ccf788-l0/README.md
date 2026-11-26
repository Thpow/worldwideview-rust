# ECBs on Manoa Campus — Emergency Call Boxes

WorldWideView Rust data-source package for `arcgis.e1ccf788cf48.l0`.

ArcGIS FeatureServer layer 'Emergency Call Boxes' from 'ECBs on Manoa Campus'. This is a feature layer built to collect the location points of emergency call boxes (ECBs) on the University of Hawaii at Manoa campus in order to create an app that can be used by students, faculty, staff, and the community to find ECBs closest to them in the event of an emergency, if they are walking home at night, or if they do not feel safe.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e1ccf788cf4842b0a940d1847dda1384
- Service: https://services1.arcgis.com/x4h61KaW16vFs7PM/arcgis/rest/services/ECBs_on_Manoa_Campus/FeatureServer
- Layer: `Emergency Call Boxes` (`esriGeometryPoint`)
- Owner: `achien`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

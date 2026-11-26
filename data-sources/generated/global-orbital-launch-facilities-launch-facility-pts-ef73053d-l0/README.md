# Global Orbital Launch Facilities — Launch Facility Pts

WorldWideView Rust data-source package for `arcgis.ef73053db8a7.l0`.

ArcGIS FeatureServer layer 'Launch_Facility_Pts' from 'Global Orbital Launch Facilities'. Spaceport and launch facilities around the world that have attempted to send a rocket into orbit, between 1957 (the first orbit) and December 2020. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ef73053db8a747a0b0c6dcbd6425498d
- Service: https://services6.arcgis.com/IVkcOuGmSHJNYFfQ/arcgis/rest/services/Global_Launch_Facilities/FeatureServer
- Layer: `Launch_Facility_Pts` (`esriGeometryPoint`)
- Owner: `Koelker12`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

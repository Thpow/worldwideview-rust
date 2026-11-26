# Travel Advisories — travel advisories points

WorldWideView Rust data-source package for `arcgis.2a2cf052bbce.l0`.

ArcGIS FeatureServer layer 'travel_advisories_points' from 'Travel Advisories'. A real time data feed showing locations of roadwork, traffic incidents, and special events.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2a2cf052bbce48eb92f492e8b4813627
- Service: https://services9.arcgis.com/dEM0v3itWrU2mnNn/arcgis/rest/services/travel_advisories/FeatureServer
- Layer: `travel_advisories_points` (`esriGeometryPoint`)
- Owner: `wcb_data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

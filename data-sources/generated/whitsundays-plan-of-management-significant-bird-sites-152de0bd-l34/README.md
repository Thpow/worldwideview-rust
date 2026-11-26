# Whitsundays Plan of Management — Significant Bird Sites

WorldWideView Rust data-source package for `arcgis.152de0bddaab.l34`.

ArcGIS FeatureServer layer 'Significant Bird Sites' from 'Whitsundays Plan of Management '. A layer containing the Whitsundays Plan of Management (WPOM) datasets including boundary, significant bird sites, level of use at setting locations, regular aircraft landing areas, and designated watersports areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=152de0bddaab46669d8e510ea575a4cf
- Service: https://services-ap1.arcgis.com/8gXWSCxaJlFIfiTr/arcgis/rest/services/Whitsundays_Plan_of_Management_20/FeatureServer
- Layer: `Significant Bird Sites` (`esriGeometryPolygon`)
- Owner: `gbrmpa_open_data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

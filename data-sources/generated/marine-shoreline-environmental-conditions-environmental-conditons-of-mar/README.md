# Marine Shoreline Environmental Conditions — Environmental conditons of marine shorelines

WorldWideView Rust data-source package for `arcgis.8ddf7142e89f.l0`.

ArcGIS FeatureServer layer 'Environmental conditons of marine shorelines' from 'Marine Shoreline Environmental Conditions'. Used to show low, medium and high quality environmental conditions, and is the basis for determining standards or modifications of standards related to aquatic areas, wetlands complexes and RA zone clearing limits.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8ddf7142e89f402da6836d5e4f0ee0c4
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/SHORELINE_CONDITION_LINE_236/FeatureServer
- Layer: `Environmental conditons of marine shorelines` (`esriGeometryPolyline`)
- Owner: `KingCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

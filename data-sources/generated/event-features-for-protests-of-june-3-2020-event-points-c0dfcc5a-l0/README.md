# Event Features for Protests of June 3 2020 — Event Points

WorldWideView Rust data-source package for `arcgis.c0dfcc5a1102.l0`.

ArcGIS FeatureServer layer 'Event Points' from 'Event Features for Protests of June 3 2020'. Features for editing and dynamic tracking of events leading up to, during, and post event. This is for the protest and demonstration march of June 3, 2020 in Rocky Mount, VA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c0dfcc5a11024288815920dfd6fc28b1
- Service: https://services9.arcgis.com/AzdpqVmJ5GjGWCoI/arcgis/rest/services/Event_Features_for_Protests_of_June_3_2020/FeatureServer
- Layer: `Event Points` (`esriGeometryPoint`)
- Owner: `FC.GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

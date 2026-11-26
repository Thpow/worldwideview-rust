# TRT Project Status — Strawberry Hand Lines

WorldWideView Rust data-source package for `arcgis.f3224a042d9c.l6`.

ArcGIS FeatureServer layer 'Strawberry_Hand_Lines' from 'TRT_Project_Status_WFL1'. This is an interactive map that includes past, ongoing, and upcoming projects at TRT. This map can be embedded into the Tuolumne.org website to allow grant funders, donors, the County, USFS, and the public to learn about TRT projects and track progress.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f3224a042d9c4446b3e5f4945c16d7ca
- Service: https://services6.arcgis.com/1vJRPGIS8BjKUEv9/arcgis/rest/services/TRT_Project_Status_WFL1/FeatureServer
- Layer: `Strawberry_Hand_Lines` (`esriGeometryPolyline`)
- Owner: `tuolumneriver`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

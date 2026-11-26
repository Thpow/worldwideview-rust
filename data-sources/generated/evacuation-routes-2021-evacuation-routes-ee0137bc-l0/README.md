# Evacuation Routes 2021 — Evacuation Routes

WorldWideView Rust data-source package for `arcgis.ee0137bc28ca.l0`.

ArcGIS FeatureServer layer 'Evacuation Routes' from 'Evacuation Routes 2021'. This GIS dataset represents major roads that are designated as evacuation routes in the event of an emergency evacuation in Hillsborough County, FL.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ee0137bc28ca4becbb64d3465f5b408f
- Service: https://services.arcgis.com/apTfC6SUmnNfnxuF/arcgis/rest/services/Evacuation_Routes_2021/FeatureServer
- Layer: `Evacuation Routes` (`esriGeometryPolyline`)
- Owner: `curt.walker.hc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

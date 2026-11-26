# Watersheds_PCT: Watersheds_PCT

WorldWideView Rust data-source package for `arcgis.b8f94cb393bd.l0`.

ArcGIS FeatureServer layer 'Watersheds_PCT' from 'Watersheds_PCT'. The intent of defining Hydrologic Units (HU) within the Watershed Boundary Dataset is to establish a base-line drainage boundary framework, accounting for all land and surface areas. Hydrologic units are intended to be used as a tool for water-resource management and planning activities particularly for site-specific and localized studies requiring

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b8f94cb393bd44f2b3bb43260ae68375
- Service: https://services5.arcgis.com/ZldHa25efPFpMmfB/arcgis/rest/services/Watersheds_PCT/FeatureServer
- Layer: `Watersheds_PCT` (`esriGeometryPolygon`)
- Owner: `PCTA_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

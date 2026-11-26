# Glaciers — Glac

WorldWideView Rust data-source package for `arcgis.ea4792864e45.l0`.

ArcGIS FeatureServer layer 'Glac' from 'Glaciers'. Glaciers and icefields for the Howe Sound area. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ea4792864e454f0c8dfbdd53f4084065
- Service: https://services9.arcgis.com/rLkpFp1GxgPDr9HL/arcgis/rest/services/Glac/FeatureServer
- Layer: `Glac` (`esriGeometryPolygon`)
- Owner: `dsfgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

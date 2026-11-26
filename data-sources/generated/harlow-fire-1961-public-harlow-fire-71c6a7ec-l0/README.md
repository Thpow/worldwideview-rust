# Harlow Fire 1961 (Public) — Harlow Fire

WorldWideView Rust data-source package for `arcgis.71c6a7ec6686.l0`.

ArcGIS FeatureServer layer 'Harlow_Fire' from 'Harlow Fire 1961 (Public)'. Provides a reasonable view of the spatial distribution of past large fires. Due to missing perimeters (see Use Limitations) this layer should be used carefully...

- ArcGIS item: https://www.arcgis.com/home/item.html?id=71c6a7ec66864399bd673822092f22aa
- Service: https://services2.arcgis.com/wEula7SYiezXcdRv/arcgis/rest/services/Harlow_Fire/FeatureServer
- Layer: `Harlow_Fire` (`esriGeometryPolygon`)
- Owner: `CountyofMariposa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

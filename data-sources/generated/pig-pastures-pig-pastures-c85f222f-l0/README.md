# Pig Pastures

WorldWideView Rust data-source package for `arcgis.c85f222f7ec0.l0`.

ArcGIS FeatureServer layer 'Pig Pastures' from 'Pig Pastures'. Layer for collecting pig pastures and associated data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c85f222f7ec04ecd958bb3f0474df3c2
- Service: https://services5.arcgis.com/m2G1HX6mtf0Iwoos/arcgis/rest/services/Pig_Pastures_V1/FeatureServer
- Layer: `Pig Pastures` (`esriGeometryPolygon`)
- Owner: `elijahg@stonebarnscenter.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

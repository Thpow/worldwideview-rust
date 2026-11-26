# Wasatch Avalanche — wasatavl

WorldWideView Rust data-source package for `arcgis.7ab921a882b1.l0`.

ArcGIS FeatureServer layer 'wasatavl' from 'Wasatch_Avalanche'. Wasatch avalanche layer from avalanchmapping.org. Winter 2026

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7ab921a882b14bbdaeef17e75a944dc6
- Service: https://services5.arcgis.com/vAN1UOB7DAkfLV82/arcgis/rest/services/Wasatch_Avalanche/FeatureServer
- Layer: `wasatavl` (`esriGeometryPolygon`)
- Owner: `jburton@msd.utah.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

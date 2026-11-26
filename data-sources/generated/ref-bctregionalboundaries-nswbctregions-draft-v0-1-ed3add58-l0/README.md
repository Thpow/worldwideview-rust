# REF BCT Regional Boundaries — Nswbct Regions

WorldWideView Rust data-source package for `arcgis.ed3add5827d4.l0`.

ArcGIS FeatureServer layer 'NSWBCTRegions_Draft_v0.1' from 'REF_BCTRegionalBoundaries'. Regional boundaries for the NSW Biodiversity Conservation Trust.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ed3add5827d440f8817abeb2c197e7be
- Service: https://services1.arcgis.com/RYwXzrqre8JeYrSa/arcgis/rest/services/BCT_Regional_Boundaries/FeatureServer
- Layer: `NSWBCTRegions_Draft_v0.1` (`esriGeometryPolygon`)
- Owner: `BCT_Enterprise_BCT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

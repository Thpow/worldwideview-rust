# Texas County Boundaries

WorldWideView Rust data-source package for `arcgis.6a0c8917e041.l0`.

ArcGIS FeatureServer layer 'Texas_County_Boundaries' from 'Texas County Boundaries'. This dataset represents Texas county boundaries and contains attribute information for disaster declarations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6a0c8917e0414b4a835276155a854f21
- Service: https://services3.arcgis.com/13DnfApjhE0EY9ik/arcgis/rest/services/Texas_County_Boundaries/FeatureServer
- Layer: `Texas_County_Boundaries` (`esriGeometryPolygon`)
- Owner: `CDR-GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

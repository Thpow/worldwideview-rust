# Canal — Bridges

WorldWideView Rust data-source package for `arcgis.e824ad18da2d.l4`.

ArcGIS FeatureServer layer 'Bridges' from 'Canal'. This map service depicts canal alignments, ROW, and stationing for the Ogden Box Elder Canal and South Ogden Canal.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e824ad18da2d4dc4b7b55d203531a4b1
- Service: https://services5.arcgis.com/eGcz6v4vGAUxtmgH/arcgis/rest/services/Canal/FeatureServer
- Layer: `Bridges` (`esriGeometryPoint`)
- Owner: `pineviewwater`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

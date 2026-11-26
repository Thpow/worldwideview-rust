# Astro Service Events

WorldWideView Rust data-source package for `arcgis.cca5f7bb75a9.l0`.

ArcGIS FeatureServer layer 'Events' from 'AstroServiceEvents'. Events for OCIT's April Map of the Month.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cca5f7bb75a948e8a67ed29a433bfd9c
- Service: https://services1.arcgis.com/GE4Idg9FL97XBa3P/arcgis/rest/services/AstroServiceEvents/FeatureServer
- Layer: `Events` (`esriGeometryPoint`)
- Owner: `OCAGOAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

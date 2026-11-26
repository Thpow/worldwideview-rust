# CPW All Species Activity Mapping Data Web Services — Bighorn Migration Patterns

WorldWideView Rust data-source package for `arcgis.fa034cfa3c5c.l8`.

ArcGIS FeatureServer layer 'Bighorn Migration Patterns' from 'CPW All Species Activity Mapping Data Web Services'. This is part of the Species Activity Mapping (SAM), which provides information on wildlife distributions to public and private agencies and individuals, for environmental assessment, land management resource planning and general scientific reference.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fa034cfa3c5c4514a4712dee59e7d50b
- Service: https://services5.arcgis.com/ttNGmDvKQA7oeDQ3/arcgis/rest/services/CPWSpeciesData/FeatureServer
- Layer: `Bighorn Migration Patterns` (`esriGeometryPolyline`)
- Owner: `rsaccoCPW`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

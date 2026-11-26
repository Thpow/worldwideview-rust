# Temecula Viewer — Substations

WorldWideView Rust data-source package for `arcgis.1b1194423c3e.l1`.

ArcGIS FeatureServer layer 'Substations' from 'TemeculaViewer_WFL1'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1b1194423c3e4084840a258d2d39856e
- Service: https://services3.arcgis.com/IgR6ay8jzuIj7VSF/arcgis/rest/services/TemeculaViewer_WFL1/FeatureServer
- Layer: `Substations` (`esriGeometryPoint`)
- Owner: `stephen.jarrett@temeculaca.gov_temecula`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

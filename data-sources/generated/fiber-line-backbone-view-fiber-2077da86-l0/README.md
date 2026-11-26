# Fiber Line Backbone VIEW — Fiber

WorldWideView Rust data-source package for `arcgis.2077da867ffe.l0`.

ArcGIS FeatureServer layer 'Fiber' from 'Fiber Line Backbone VIEW'. This is the fiber line map for the website. It is current as of January 11th, 2018. This is a view of the fiberline data and can't be edited.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2077da867ffe4e2bb2882ce70e8b5654
- Service: https://services2.arcgis.com/qzGaVFGfQxn25AYB/arcgis/rest/services/Fiber_Line_Backbone_VIEW/FeatureServer
- Layer: `Fiber` (`esriGeometryPolyline`)
- Owner: `CentennialGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# Arataki — Shipping Routes

WorldWideView Rust data-source package for `arcgis.0679e1cd5b0d.l0`.

ArcGIS FeatureServer layer 'Shipping Routes' from 'Arataki: Shipping Routes'. Significant regional coastal shipping flows that carry freight within Aotearoa waters.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0679e1cd5b0d44aeafa4c4cb61794238
- Service: https://services.arcgis.com/CXBb7LAjgIIdcsPt/arcgis/rest/services/Shipping_Routes/FeatureServer
- Layer: `Shipping Routes` (`esriGeometryPolyline`)
- Owner: `Publisher_NZTA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

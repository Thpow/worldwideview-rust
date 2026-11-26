# Zoning — Zoning Districts

WorldWideView Rust data-source package for `arcgis.aeebb2d28d3d.l0`.

ArcGIS FeatureServer layer 'Zoning Districts' from 'Zoning'. Zoning districts for Vilas County, Wisconsin, including shoreland and airport height zoning overlays.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aeebb2d28d3d4f04a1a3adaf7a4feb89
- Service: https://maps.vilascountywi.gov/vilasgis/rest/services/V4/Zoning/FeatureServer
- Layer: `Zoning Districts` (`esriGeometryPolygon`)
- Owner: `adamg.vilas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

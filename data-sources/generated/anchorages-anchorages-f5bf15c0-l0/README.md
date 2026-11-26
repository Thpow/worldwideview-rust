# Anchorages

WorldWideView Rust data-source package for `arcgis.f5bf15c0ca35.l0`.

ArcGIS FeatureServer layer 'Anchorages' from 'Anchorages'. Anchorage areas are designated places where boats and ships can safely drop anchor.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f5bf15c0ca354ff69f52faf62dc92aab
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/Anchorages/FeatureServer
- Layer: `Anchorages` (`esriGeometryPolygon`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

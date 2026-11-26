# Avalanche Zones

WorldWideView Rust data-source package for `arcgis.8ea803f408ee.l0`.

ArcGIS FeatureServer layer 'Avalanche Zones' from 'Avalanche Zones'. Kenai Peninsula Borough Avalanche Zones, digitized from https://dggs.alaska.gov/webpubs/dggs/pr/text/pr081.pdf

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8ea803f408ee4ddc95ce1111ea025ae3
- Service: https://services.arcgis.com/ba4DH9pIcqkXJVfl/arcgis/rest/services/Avalanche_Zones/FeatureServer
- Layer: `Avalanche Zones` (`esriGeometryPolygon`)
- Owner: `KPBAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

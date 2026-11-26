# Livestock Districts (KaliW dc)

WorldWideView Rust data-source package for `arcgis.dcca375c3830.l0`.

ArcGIS FeatureServer layer 'LivestockDistricts' from 'LivestockDistricts'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dcca375c38304c0a80c2bd1e9522bfec
- Service: https://services1.arcgis.com/znO8Hz1SuVVohYhZ/arcgis/rest/services/LivestockDistricts/FeatureServer
- Layer: `LivestockDistricts` (`esriGeometryPolygon`)
- Owner: `KaliW_dc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

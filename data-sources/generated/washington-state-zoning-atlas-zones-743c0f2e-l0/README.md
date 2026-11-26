# Washington State Zoning Atlas — Zones

WorldWideView Rust data-source package for `arcgis.743c0f2e1c1b.l0`.

ArcGIS FeatureServer layer 'Zones' from 'Washington State Zoning Atlas'. The Washington State Zoning Atlas (“WAZA” or “Atlas”) is a centralized database of spatial zoning data, hosted by the Washington Department of Commerce. It provides simplified and accessible zoning information for Washington’s 39 counties and 281 cities (320 jurisdictions total) to the public. The interactive map and downloadable database illustrat

- ArcGIS item: https://www.arcgis.com/home/item.html?id=743c0f2e1c1b4a438452c4d40ff53d74
- Service: https://services6.arcgis.com/tboeqGwETr5ppr5Q/arcgis/rest/services/WAZA_Prototype_Layers/FeatureServer
- Layer: `Zones` (`esriGeometryPolygon`)
- Owner: `teddy.davenport@commerce.wa.gov_WACommerce`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

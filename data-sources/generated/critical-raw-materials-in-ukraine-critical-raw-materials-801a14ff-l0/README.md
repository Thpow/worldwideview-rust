# Critical Raw Materials in Ukraine — Critical Raw Materials

WorldWideView Rust data-source package for `arcgis.801a14ffd978.l0`.

ArcGIS FeatureServer layer 'Critical Raw Materials' from 'Critical Raw Materials in Ukraine'. Data from Ministry of Environmental Protection and Natural Resources of Ukraine: https://www.geo.gov.ua/wp-content/uploads/presentations/en/investment-opportunities-in-exploration-production-strategic-and-critical-minerals.pdf

- ArcGIS item: https://www.arcgis.com/home/item.html?id=801a14ffd978459e9970f5a1d4c1dfe9
- Service: https://services5.arcgis.com/SaBe5HMtmnbqSWlu/arcgis/rest/services/Critical_Raw_Materials/FeatureServer
- Layer: `Critical Raw Materials` (`esriGeometryPolygon`)
- Owner: `thestudyofwar`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# Settlement Framework Mapping — SF Catchment Boundaries2018

WorldWideView Rust data-source package for `arcgis.f161adec4a60.l0`.

ArcGIS FeatureServer layer 'SFCatchmentBoundaries2018' from 'Settlement Framework Mapping'. Town mapping for Layer 2B and Layer 3 Towns. Mapping includes town boundaries, town centre boundaries, amenity, tourism and opportunity sites.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f161adec4a6046a69bb080ab03cc0b4c
- Service: https://services2.arcgis.com/WRtfelnPg3R7bCEW/arcgis/rest/services/SettlementFrameworkMapping/FeatureServer
- Layer: `SFCatchmentBoundaries2018` (`esriGeometryPolygon`)
- Owner: `DonegalGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

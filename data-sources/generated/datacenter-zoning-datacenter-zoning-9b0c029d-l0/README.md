# DataCenter Zoning

WorldWideView Rust data-source package for `arcgis.9b0c029d2632.l0`.

ArcGIS FeatureServer layer 'DataCenter_Zoning' from 'DataCenter_Zoning'. Chester County municipalities that have adopted or received zoning ordinance proposals regarding data centers. Last updated: November 23, 2026.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9b0c029d26324b0e8f9332f934754586
- Service: https://services.arcgis.com/G4S1dGvn7PIgYd6Y/arcgis/rest/services/DataCenter_Municipalities/FeatureServer
- Layer: `DataCenter_Zoning` (`esriGeometryPolygon`)
- Owner: `cmurtoff_Chesco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

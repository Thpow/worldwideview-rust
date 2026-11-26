# Development Reference Layers — Irrigation Districts

WorldWideView Rust data-source package for `arcgis.d611e49a8b65.l1`.

ArcGIS FeatureServer layer 'IrrigationDistricts' from 'Development Reference Layers'. Kings County Community Development Agency hosts this data for Departmental and Community use.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d611e49a8b654d13b229729b36cee87e
- Service: https://services3.arcgis.com/24gLq1DBBzDfd0cZ/arcgis/rest/services/Development_Reference_Layers/FeatureServer
- Layer: `IrrigationDistricts` (`esriGeometryPolygon`)
- Owner: `CKinney21`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

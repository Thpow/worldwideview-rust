# CA2500 Setback Analysis — Active Oil and Gas within 1,000'

WorldWideView Rust data-source package for `arcgis.bb3d769de8ae.l1`.

ArcGIS FeatureServer layer 'Active Oil and Gas within 1,000'' from 'CA2500SetbackAnalysis'. The layers in the map show how setback regulations would impact oil and gas wells in California. Wells within setback distances of 1,000'; 1,500'; and 2,500' from residences and other occupied structures such as hospitals and schools.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bb3d769de8ae4ae49260a3f64e16d802
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/CA2500SetbackAnalysis/FeatureServer
- Layer: `Active Oil and Gas within 1,000'` (`esriGeometryPoint`)
- Owner: `Ferrar@FracTracker.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

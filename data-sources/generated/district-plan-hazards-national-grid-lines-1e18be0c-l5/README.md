# District Plan Hazards — National Grid Lines

WorldWideView Rust data-source package for `arcgis.1e18be0ca0e8.l5`.

ArcGIS FeatureServer layer 'National Grid Lines' from 'District Plan Hazards'. Upper Hutt's current District Plan Hazards. See Upper Hutt City Council's District Plan for more information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1e18be0ca0e84997b64fe73970433e7e
- Service: https://maps.upperhutt.govt.nz/arcgis/rest/services/District_Plan_Hazards/FeatureServer
- Layer: `National Grid Lines` (`esriGeometryPolyline`)
- Owner: `connor.spence_UHCC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

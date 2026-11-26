# National Dispatch Locations Public — National Dispatch Locations

WorldWideView Rust data-source package for `arcgis.b8793ce5b241.l0`.

ArcGIS FeatureServer layer 'National_Dispatch_Locations' from 'National Dispatch Locations Public'. Point locations depicting the Wildland Fire Dispatch Center Offices within the USA from which resources are ordered, mobilized or assigned to an incident, and/or demobilized. Each Dispatch Center Office administers all lands contained within its specific Tier Dispatch Boundary. Dispatch Center locations are provided for Tier 1, 2, and 3 Dispatch Ar

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b8793ce5b2414754b804daf783fcc34a
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/DMP_National_Dispatch_Locations_Public/FeatureServer
- Layer: `National_Dispatch_Locations` (`esriGeometryPoint`)
- Owner: `DMP_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# PAD-US 3.0 Manager Type — Protected Areas Database of the United States (PAD-US)

WorldWideView Rust data-source package for `arcgis.f0c68c83c88a.l0`.

ArcGIS FeatureServer layer 'Protected Areas Database of the United States (PAD-US) v3.0' from 'PAD-US 3.0 Manager Type'. PAD-US 3.0 Manager Type - Service representing coarse level land manager description from "Agency Type" Domain, "Manager Type" Field (for example, Federal, Tribal, State, Local Gov, Private). Use for broad categorization of manager levels, for general depictions of who manages what areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f0c68c83c88a46dcbb80fd33780ee9f5
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/Manager_Type/FeatureServer
- Layer: `Protected Areas Database of the United States (PAD-US) v3.0` (`esriGeometryPolygon`)
- Owner: `sboyer@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

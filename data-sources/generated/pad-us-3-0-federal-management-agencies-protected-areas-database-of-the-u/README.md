# PAD-US 3.0 Federal Management Agencies — Protected Areas Database of the United States (PAD-US)

WorldWideView Rust data-source package for `arcgis.562afaf9385a.l0`.

ArcGIS FeatureServer layer 'Protected Areas Database of the United States (PAD-US) v3.0' from 'PAD-US 3.0 Federal Management Agencies'. PAD-US 3.0 Federal Management Agencies - Federal managers or administrative agencies by name. Use to depict individual federal management agencies (no state, local or private lands). This map is based on the Combined Proclamation, Marine, Fee, Designation, Easement feature class.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=562afaf9385a45598f919739bac474e9
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/Federal_Management_Agencies/FeatureServer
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

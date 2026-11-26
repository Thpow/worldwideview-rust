# Sandbag Site Locations Public view — Sandbag Site Prod

WorldWideView Rust data-source package for `arcgis.0a549a07bf57.l0`.

ArcGIS FeatureServer layer 'SandbagSiteProd' from 'Sandbag Site Locations Public view'. This layer shows the location of active sandbag sites for use in the public facing emergency dashboard.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0a549a07bf574dd09f8288f03127ab7d
- Service: https://services2.arcgis.com/dEKgZETqwmDAh1rP/arcgis/rest/services/Sandbag_Site_Location_Public_view/FeatureServer
- Layer: `SandbagSiteProd` (`esriGeometryPoint`)
- Owner: `BrisbaneCityCouncil`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# Traffic Advisories PublicView — Traffic Advisory Point

WorldWideView Rust data-source package for `arcgis.60fc92367108.l0`.

ArcGIS FeatureServer layer 'Traffic Advisory Point' from 'TrafficAdvisories_PublicView'. Traffic Advisories in the City of Kent

- ArcGIS item: https://www.arcgis.com/home/item.html?id=60fc92367108457eb578eb514f32f284
- Service: https://services3.arcgis.com/AME2ELqJ7UG0JjrU/arcgis/rest/services/TrafficAdvisories_PublicView/FeatureServer
- Layer: `Traffic Advisory Point` (`esriGeometryPoint`)
- Owner: `hbrackett@kentwa.gov_cityofkent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# Infrastructure — Community Mailboxes

WorldWideView Rust data-source package for `arcgis.eb606afa2a53.l0`.

ArcGIS FeatureServer layer 'Community Mailboxes' from 'Infrastructure'. For Public Use

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eb606afa2a534fceaa6a38462bf84c09
- Service: https://services3.arcgis.com/iyxn6vYlFg33dv0b/arcgis/rest/services/Infrastructure/FeatureServer
- Layer: `Community Mailboxes` (`esriGeometryPoint`)
- Owner: `seth.whitney@strathmore.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

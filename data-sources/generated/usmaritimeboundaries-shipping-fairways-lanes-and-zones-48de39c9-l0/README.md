# US Maritime Boundaries — Shipping Fairways, Lanes, and Zones

WorldWideView Rust data-source package for `arcgis.48de39c9124b.l0`.

ArcGIS FeatureServer layer 'Shipping Fairways, Lanes, and Zones' from 'USMaritimeBoundaries'. Maritime boundaries retrievd from NOAA's US Maritime Limits and Boundaries website.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=48de39c9124b451c9076efe1665ba7b5
- Service: https://services.arcgis.com/hRUr1F8lE8Jq2uJo/arcgis/rest/services/USMaritimeBoundaries/FeatureServer
- Layer: `Shipping Fairways, Lanes, and Zones` (`esriGeometryPolygon`)
- Owner: `johnfry10`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

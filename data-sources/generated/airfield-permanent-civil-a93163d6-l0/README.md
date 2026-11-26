# Airfield — Permanent Civil

WorldWideView Rust data-source package for `arcgis.a93163d6978a.l0`.

ArcGIS FeatureServer layer 'Permanent Civil' from 'Airfield'. NGA’s comprehensive holding of airfields infrastructure data within 4,500 KM of the North Pole.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a93163d6978a4764b1329a74e8cc2c3e
- Service: https://services1.arcgis.com/cc7nIINtrZ67dyVJ/arcgis/rest/services/Airfield/FeatureServer
- Layer: `Permanent Civil` (`esriGeometryPoint`)
- Owner: `nga_arctic_summit`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

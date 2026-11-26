# Maryland Bridge Structures (External) — Bridge Structures (Points)

WorldWideView Rust data-source package for `arcgis.9136edfaef35.l0`.

ArcGIS FeatureServer layer 'Bridge Structures (Points)' from 'Maryland Bridge Structures (External)'. Maryland Bridge / Structures data consists of point & linear geometric features which represent the geographic location & extent of bridge / structures along roadways throughout the State of Maryland. Maryland Bridge / Structures data is owned & maintained by the MDOT SHA Office of Structures (OOS).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9136edfaef354936a611402eea45731f
- Service: https://services.arcgis.com/njFNhDsUCentVYJW/arcgis/rest/services/Maryland_Bridge_External/FeatureServer
- Layer: `Bridge Structures (Points)` (`esriGeometryPoint`)
- Owner: `MDOTSHA.GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.

# BD TOPO — main.adresse ban

WorldWideView Rust data-source package for `arcgis.c871f3c51cef.l0`.

ArcGIS FeatureServer layer 'main.adresse_ban' from 'BD TOPO'. La BD TOPO® est une description vectorielle 3D (structurée en objets) des éléments du territoire et de ses infrastructures, de précision métrique, exploitable à des échelles allant du 1 : 2 000 au 1 : 50 000. Celle-ci est la base de données mise à jour pour le département de Seine Maritime en décembre 2024 Elle couvre de manière cohérente l’ensembl

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c871f3c51cef441a83847c9c8de30072
- Service: https://services-eu1.arcgis.com/0CECaapDMdbTlLpy/arcgis/rest/services/BD_TOPO/FeatureServer
- Layer: `main.adresse_ban` (`esriGeometryPoint`)
- Owner: `cgrenet6`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
